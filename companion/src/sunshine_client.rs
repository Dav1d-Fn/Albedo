use crate::request_language::RequestLanguage;
use std::io::Write;
use std::process::Stdio;

use serde_json::Value;

use crate::companion_config::CompanionConfig;
use crate::host_environment::HostEnvironment;

/// Sunshine's web API (self-signed HTTPS, Basic Auth). Uses curl; the login goes in through
/// stdin so it never shows up in the process list.
pub struct SunshineClient
{
    config: CompanionConfig,
}

impl SunshineClient
{
    pub fn new(config: CompanionConfig) -> SunshineClient
    {
        SunshineClient { config }
    }

    pub fn list_apps(&self) -> Result<Vec<Value>, String>
    {
        let response_body = self.request("GET", "/api/apps", None)?;
        let app_list: Value = serde_json::from_str(&response_body)
            .map_err(|_| RequestLanguage::pick("Sunshine liefert keine gültige App-Liste", "Sunshine returned no valid app list"))?;
        Ok(app_list["apps"].as_array().cloned().unwrap_or_default())
    }

    pub fn app_names(&self) -> Result<Vec<String>, String>
    {
        Ok(self
            .list_apps()?
            .iter()
            .filter_map(|app| app["name"].as_str().map(String::from))
            .collect())
    }

    pub fn add_app(&self, app: &Value) -> Result<(), String>
    {
        self.request("POST", "/api/apps", Some(&app.to_string())).map(|_| ())
    }

    /// Replaces the app at a list position (Sunshine updates when "index" is not -1).
    pub fn update_app(&self, app_index: usize, app: &Value) -> Result<(), String>
    {
        let mut indexed_app = app.clone();
        indexed_app["index"] = serde_json::json!(app_index);
        self.add_app(&indexed_app)
    }

    /// Sunshine deletes by list position, so look the name up first.
    pub fn delete_app(&self, app_name: &str) -> Result<(), String>
    {
        let app_index = self
            .app_names()?
            .iter()
            .position(|name| name == app_name)
            .ok_or_else(|| RequestLanguage::pick(&format!("„{}“ gibt es in Sunshine nicht", app_name), &format!("\"{}\" doesn't exist in Sunshine", app_name)))?;
        self.request("DELETE", &format!("/api/apps/{}", app_index), None).map(|_| ())
    }

    /// Ends the running app like "Quit session" in Moonlight: also runs the undo commands, so the
    /// monitors go back. Fine when nothing runs.
    pub fn close_running_app(&self) -> Result<(), String>
    {
        self.request("POST", "/api/apps/close", Some("{}")).map(|_| ())
    }

    /// Devices paired with Sunshine (Moonlight clients) as (uuid, name).
    pub fn paired_clients(&self) -> Result<Vec<(String, String)>, String>
    {
        let response_body = self.request("GET", "/api/clients/list", None)?;
        let client_list: Value = serde_json::from_str(&response_body)
            .map_err(|_| RequestLanguage::pick("Sunshine liefert keine gültige Geräteliste", "Sunshine returned no valid device list"))?;
        Ok(client_list["named_certs"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|client| Some((client["uuid"].as_str()?.to_string(), client["name"].as_str().unwrap_or_default().to_string())))
            .collect())
    }

    pub fn unpair(&self, client_uuid: &str) -> Result<(), String>
    {
        let body = serde_json::json!({ "uuid": client_uuid }).to_string();
        self.request("POST", "/api/clients/unpair", Some(&body)).map(|_| ())
    }

    /// Moonlight clients waiting for their PIN, as (pairing id, device name, address).
    /// Sunshine before 2026 has no such list: then this fails and the PIN goes without an id.
    pub fn pending_pairings(&self) -> Result<Vec<(String, String, String)>, String>
    {
        let response_body = self.request("GET", "/api/pin", None)?;
        let answer: Value = serde_json::from_str(&response_body).unwrap_or_default();
        let pairings = answer["pairings"]
            .as_array()
            .ok_or_else(|| RequestLanguage::pick("Sunshine kennt keine Liste wartender Geräte", "Sunshine has no list of waiting devices"))?;
        Ok(pairings
            .iter()
            .filter_map(|pairing|
            {
                Some((
                    pairing["id"].as_str()?.to_string(),
                    pairing["name"].as_str().unwrap_or_default().to_string(),
                    pairing["address"].as_str().unwrap_or_default().to_string(),
                ))
            })
            .collect())
    }

    /// Answers the PIN a Moonlight client shows while it waits for pairing. `pairing_id` picks the
    /// waiting client (Sunshine 2026 needs it). Sunshine says `"status": true` when the client
    /// took the PIN.
    pub fn pair(&self, pin: &str, device_name: &str, pairing_id: Option<&str>) -> Result<(), String>
    {
        let mut body = serde_json::json!({ "pin": pin, "name": device_name });
        if let Some(pairing_id) = pairing_id
        {
            body["pairing_id"] = Value::String(pairing_id.to_string());
        }
        let response_body = self.request("POST", "/api/pin", Some(&body.to_string()))?;
        let answer: Value = serde_json::from_str(&response_body).unwrap_or_default();
        // Older Sunshine versions sent the string "true".
        let paired = answer["status"] == Value::Bool(true) || answer["status"] == "true";
        if paired
        {
            Ok(())
        }
        else
        {
            Err(RequestLanguage::pick("Koppeln fehlgeschlagen: PIN falsch?", "Pairing failed: wrong PIN?"))
        }
    }

    fn request(&self, method: &str, path: &str, json_body: Option<&str>) -> Result<String, String>
    {
        if !self.config.has_sunshine_login()
        {
            // Shown on the Deck, so no PC file path here.
            return Err(RequestLanguage::pick("Sunshine-Login fehlt im PC-Helfer", "The PC companion has no Sunshine login"));
        }

        let base_url = self.config.sunshine_url.trim_end_matches('/');
        let mut curl_config = String::new();
        curl_config += &format!("user = \"{}:{}\"\n", Self::escape(&self.config.sunshine_user), Self::escape(&self.config.sunshine_password));
        curl_config += &format!("url = \"{}{}\"\n", base_url, path);
        curl_config += &format!("request = \"{}\"\n", method);
        // Sunshine's CSRF check wants a same-origin request.
        curl_config += &format!("header = \"Origin: {}\"\n", base_url);
        if let Some(json_body) = json_body
        {
            curl_config += "header = \"Content-Type: application/json\"\n";
            curl_config += &format!("data-binary = \"{}\"\n", Self::escape(json_body));
        }

        let mut curl_process = HostEnvironment::command("curl")
            .args(["-sk", "--max-time", "10", "-w", "\n%{http_code}", "-K", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("{}: {}", RequestLanguage::pick("curl nicht startbar", "Cannot start curl"), error))?;
        curl_process
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(curl_config.as_bytes())
            .map_err(|error| error.to_string())?;
        let curl_output = curl_process.wait_with_output().map_err(|error| error.to_string())?;

        let response_text = String::from_utf8_lossy(&curl_output.stdout).to_string();
        let (response_body, status_text) = response_text.rsplit_once('\n').unwrap_or(("", "000"));
        match status_text.trim().parse::<u16>().unwrap_or(0)
        {
            200..=299 => Ok(response_body.to_string()),
            0 => Err(RequestLanguage::pick("Sunshine nicht erreichbar", "Sunshine unreachable")),
            401 => Err(RequestLanguage::pick("Sunshine-Login falsch", "Sunshine login wrong")),
            status_code => Err(format!("{} {}: {}", RequestLanguage::pick("Sunshine antwortet mit", "Sunshine answered with"), status_code, response_body.trim())),
        }
    }

    /// The id of the app Sunshine runs right now (a stream may be connected or paused), None when
    /// nothing runs, Err when Sunshine doesn't answer. Asks `serverinfo` on Sunshine's plain HTTP
    /// port, which needs neither the login nor a client certificate.
    pub fn running_app_id(&self) -> Result<Option<String>, String>
    {
        let url = format!("http://127.0.0.1:{}/serverinfo?uniqueid=0123456789ABCDEF", Self::http_port(&self.config.sunshine_url));
        let curl_output = HostEnvironment::command("curl")
            .args(["-s", "--max-time", "3", &url])
            .stderr(Stdio::null())
            .output()
            .map_err(|error| format!("{}: {}", RequestLanguage::pick("curl nicht startbar", "Cannot start curl"), error))?;
        let serverinfo_xml = String::from_utf8_lossy(&curl_output.stdout).to_string();
        if !curl_output.status.success() || !serverinfo_xml.contains("<root")
        {
            return Err(RequestLanguage::pick("Sunshine nicht erreichbar", "Sunshine unreachable"));
        }
        Ok(Self::current_game_id(&serverinfo_xml))
    }

    /// Sunshine's HTTP port is one below its web UI port (47989 next to 47990).
    fn http_port(web_url: &str) -> u16
    {
        let web_port = web_url
            .trim_end_matches('/')
            .rsplit(':')
            .next()
            .and_then(|port_text| port_text.parse::<u16>().ok())
            .unwrap_or(47990);
        web_port.saturating_sub(1)
    }

    /// `<currentgame>123</currentgame>` from the serverinfo XML; "0" or missing = nothing runs.
    fn current_game_id(serverinfo_xml: &str) -> Option<String>
    {
        let start_tag = "<currentgame>";
        let value_start = serverinfo_xml.find(start_tag)? + start_tag.len();
        let value_length = serverinfo_xml[value_start..].find("</currentgame>")?;
        let app_id = serverinfo_xml[value_start..value_start + value_length].trim();
        if app_id.is_empty() || app_id == "0"
        {
            None
        }
        else
        {
            Some(app_id.to_string())
        }
    }

    /// Escaping for a double-quoted value in a curl config file.
    fn escape(value: &str) -> String
    {
        value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn reads_the_running_app_and_the_http_port()
    {
        assert_eq!(SunshineClient::current_game_id("<root status_code=\"200\"><currentgame>881448767</currentgame></root>").as_deref(), Some("881448767"));
        assert_eq!(SunshineClient::current_game_id("<root><currentgame>0</currentgame></root>"), None);
        assert_eq!(SunshineClient::current_game_id("<root></root>"), None);
        assert_eq!(SunshineClient::http_port("https://localhost:47990"), 47989);
        assert_eq!(SunshineClient::http_port("https://localhost:48000/"), 47999);
        assert_eq!(SunshineClient::http_port("https://localhost"), 47989);
    }
}
