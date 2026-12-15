use std::path::PathBuf;

use crate::host_environment::HostEnvironment;

/// Puts a real monitor into standby and back through DDC/CI (`ddcutil`, VCP 0xD6 "power mode").
/// The monitor itself goes dark while the GPU and KWin keep driving it: measured 2026-12-13, the
/// GPU kept its full clock that way, unlike with the output disabled (or KWin's DPMS, which stops
/// presenting on it). Best effort: without ddcutil or DDC support the monitor just stays lit.
pub struct MonitorPower;

impl MonitorPower
{
    const PROGRAM: &'static str = "ddcutil";
    const POWER_MODE_CODE: &'static str = "D6";
    const POWER_ON: &'static str = "1";
    const POWER_STANDBY: &'static str = "4";
    const SETTLE_AFTER_FAILED_WRITE: std::time::Duration = std::time::Duration::from_secs(2);

    /// Ok(()) or the reason it didn't work, for the log.
    pub fn standby(connector: &str) -> Result<(), String>
    {
        Self::set_power_mode(connector, Self::POWER_STANDBY)
    }

    pub fn wake(connector: &str) -> Result<(), String>
    {
        Self::set_power_mode(connector, Self::POWER_ON)
    }

    fn set_power_mode(connector: &str, power_mode: &str) -> Result<(), String>
    {
        let detected = Self::run(&["detect", "--brief"])?;
        let bus = Self::bus_of(&detected, connector).ok_or_else(|| format!("ddcutil finds no DDC monitor on {}", connector))?;
        let set_result = Self::run(&["setvcp", Self::POWER_MODE_CODE, power_mode, "--bus", &bus]).map(|_| ());
        if set_result.is_ok()
        {
            return set_result;
        }
        // A monitor in standby often wakes without answering the write (measured 2026-12-15 on
        // the AW3423DWF: DDCRC_NULL_RESPONSE, yet it came on), so what it reports now decides.
        std::thread::sleep(Self::SETTLE_AFTER_FAILED_WRITE);
        match Self::run(&["getvcp", Self::POWER_MODE_CODE, "--bus", &bus, "--brief"])
        {
            Ok(reported) if Self::reports_power_mode(&reported, power_mode) => Ok(()),
            _ => set_result,
        }
    }

    /// `ddcutil getvcp D6 --brief` reads "VCP D6 SNC x01".
    fn reports_power_mode(brief_output: &str, power_mode: &str) -> bool
    {
        brief_output.trim().ends_with(&format!("x{:0>2}", power_mode))
    }

    fn run(arguments: &[&str]) -> Result<String, String>
    {
        let mut command = HostEnvironment::command("timeout");
        command.arg("20").arg(Self::PROGRAM).args(arguments);
        let output = command.output().map_err(|error| format!("cannot start ddcutil: {}", error))?;
        if !output.status.success()
        {
            return Err(format!("ddcutil {} failed: {}", arguments.join(" "), String::from_utf8_lossy(&output.stderr).trim()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    /// The I2C bus number of `connector` in `ddcutil detect --brief` output, whose blocks read
    /// "I2C bus: /dev/i2c-10" and then "DRM connector: card1-DP-2".
    fn bus_of(detected: &str, connector: &str) -> Option<String>
    {
        let mut current_bus: Option<String> = None;
        for line in detected.lines()
        {
            let line = line.trim();
            if let Some(device) = line.strip_prefix("I2C bus:")
            {
                current_bus = device.trim().strip_prefix("/dev/i2c-").map(String::from);
            }
            else if let Some(drm_connector) = line.strip_prefix("DRM connector:")
            {
                // "card1-DP-2": the card prefix differs between PCs, the connector name doesn't.
                let drm_connector = drm_connector.trim();
                let name = drm_connector.split_once('-').map(|(_, name)| name).unwrap_or(drm_connector);
                if name == connector
                {
                    return current_bus;
                }
            }
        }
        None
    }
}

/// The connectors Albedo put into DDC standby and didn't wake yet, one per line in a state file.
/// The standby lives in the monitor itself and survives a reboot: when the PC goes down during a
/// stream, the login recovery (`StaleLayoutRecovery`) wakes every monitor listed here.
pub struct StandbyMarker
{
    path: PathBuf,
}

impl StandbyMarker
{
    pub fn at(path: PathBuf) -> StandbyMarker
    {
        StandbyMarker { path }
    }

    pub fn connectors(&self) -> Vec<String>
    {
        std::fs::read_to_string(&self.path)
            .unwrap_or_default()
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect()
    }

    pub fn add(&self, connector: &str)
    {
        let mut connectors = self.connectors();
        if !connectors.iter().any(|known| known == connector)
        {
            connectors.push(connector.to_string());
            self.write(&connectors);
        }
    }

    pub fn remove(&self, connector: &str)
    {
        let listed = self.connectors();
        let connectors: Vec<String> = listed.iter().filter(|known| *known != connector).cloned().collect();
        // Unchanged lists aren't rewritten: the file's time tells which login wrote it.
        if connectors.len() != listed.len()
        {
            self.write(&connectors);
        }
    }

    /// When the marker was last written; None without one.
    pub fn time(&self) -> Option<std::time::SystemTime>
    {
        std::fs::metadata(&self.path).and_then(|metadata| metadata.modified()).ok()
    }

    /// The file goes away with the last connector, so "no file" means "nothing in standby".
    fn write(&self, connectors: &[String])
    {
        if connectors.is_empty()
        {
            let _ = std::fs::remove_file(&self.path);
        }
        else
        {
            let _ = std::fs::write(&self.path, connectors.join("\n") + "\n");
        }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn finds_the_bus_of_a_connector()
    {
        let detected = "Display 1\n   I2C bus:          /dev/i2c-8\n   DRM connector:    card1-HDMI-A-1\n\n\
                        Display 2\n   I2C bus:          /dev/i2c-10\n   DRM connector:    card1-DP-2\n";
        assert_eq!(MonitorPower::bus_of(detected, "DP-2").as_deref(), Some("10"));
        assert_eq!(MonitorPower::bus_of(detected, "HDMI-A-1").as_deref(), Some("8"));
        assert_eq!(MonitorPower::bus_of(detected, "DP-3"), None);
    }

    #[test]
    fn reads_the_reported_power_mode()
    {
        assert!(MonitorPower::reports_power_mode("VCP D6 SNC x01\n", MonitorPower::POWER_ON));
        assert!(!MonitorPower::reports_power_mode("VCP D6 SNC x04\n", MonitorPower::POWER_ON));
        assert!(MonitorPower::reports_power_mode("VCP D6 SNC x04", MonitorPower::POWER_STANDBY));
    }

    #[test]
    fn the_standby_marker_lists_each_connector_once_and_goes_away_when_empty()
    {
        let path = std::env::temp_dir().join(format!("albedo-standby-test-{}", std::process::id()));
        let marker = StandbyMarker::at(path.clone());
        assert!(marker.connectors().is_empty());
        marker.add("DP-2");
        marker.add("DP-2");
        marker.add("HDMI-A-1");
        assert_eq!(marker.connectors(), vec!["DP-2", "HDMI-A-1"]);
        assert!(marker.time().is_some());
        marker.remove("DP-2");
        assert_eq!(marker.connectors(), vec!["HDMI-A-1"]);
        marker.remove("HDMI-A-1");
        assert!(!path.exists());
        assert!(marker.time().is_none());
    }
}
