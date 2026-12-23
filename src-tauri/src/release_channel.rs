use tauri::{AppHandle, Url};
use tauri_plugin_updater::{Updater, UpdaterExt};

/// Which signed GitHub releases an app updates to. The PC app uses this file too (`#[path]`).
/// "Release" is the endpoint in tauri.conf.json (`releases/latest`, which skips pre-releases);
/// "Beta" is the fixed pre-release `beta-channel`, where release.yml puts the updater files of
/// every newest build, beta or not. The updater never goes back to a lower version.
pub struct ReleaseChannel;

impl ReleaseChannel
{
    const BETA_BASE_URL: &'static str = "https://github.com/Dav1d-Fn/Albedo/releases/download/beta-channel";

    /// `updater_file`: the app's own file, `latest.json` or `latest-companion.json`.
    pub fn updater(app: &AppHandle, updater_file: &str, beta: bool) -> tauri_plugin_updater::Result<Updater>
    {
        if !beta
        {
            return app.updater();
        }
        app.updater_builder().endpoints(vec![Self::beta_url(updater_file)])?.build()
    }

    fn beta_url(updater_file: &str) -> Url
    {
        Url::parse(&format!("{}/{}", Self::BETA_BASE_URL, updater_file)).expect("fixed URL is valid")
    }
}

#[cfg(test)]
mod tests
{
    use super::ReleaseChannel;

    #[test]
    fn beta_files_come_from_the_beta_channel_release()
    {
        assert_eq!(
            ReleaseChannel::beta_url("latest.json").as_str(),
            "https://github.com/Dav1d-Fn/Albedo/releases/download/beta-channel/latest.json"
        );
    }
}
