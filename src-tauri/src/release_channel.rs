use semver::Version;
use tauri::{AppHandle, Url};
use tauri_plugin_updater::{Updater, UpdaterExt};

/// Which signed GitHub releases an app updates to. The PC app uses this file too (`#[path]`).
/// "Release" is the endpoint in tauri.conf.json (`releases/latest`, which skips pre-releases);
/// "Beta" is the fixed pre-release `beta-channel`, where release.yml puts the updater files of
/// every newest build, beta or not. A lower version
/// is only installed to leave a beta, never from a finished release.
pub struct ReleaseChannel;

impl ReleaseChannel
{
    const BETA_BASE_URL: &'static str = "https://github.com/Dav1d-Fn/Albedo/releases/download/beta-channel";

    /// `updater_file`: the app's own file, `latest.json` or `latest-companion.json`.
    /// `leave_beta`: on the Release channel, an installed beta may go back to the newest release.
    pub fn updater(
        app: &AppHandle,
        updater_file: &str,
        beta: bool,
        leave_beta: bool,
    ) -> tauri_plugin_updater::Result<Updater>
    {
        let builder = app.updater_builder();
        if beta
        {
            return builder.endpoints(vec![Self::beta_url(updater_file)])?.build();
        }
        builder
            .version_comparator(move |installed, release| Self::offers(&installed, &release.version, leave_beta))
            .build()
    }

    fn offers(installed: &Version, offered: &Version, leave_beta: bool) -> bool
    {
        let installed_is_beta = !installed.pre.is_empty();
        offered > installed || (leave_beta && installed_is_beta && offered != installed)
    }

    /// True when installing `offered` means going back from a beta to an older release.
    pub fn goes_back(installed: &str, offered: &str) -> bool
    {
        match (Version::parse(installed), Version::parse(offered))
        {
            (Ok(installed), Ok(offered)) => offered < installed,
            _ => false,
        }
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
    use semver::Version;

    fn offers(installed: &str, offered: &str, leave_beta: bool) -> bool
    {
        ReleaseChannel::offers(&Version::parse(installed).unwrap(), &Version::parse(offered).unwrap(), leave_beta)
    }

    #[test]
    fn only_a_beta_goes_back_and_only_when_asked()
    {
        assert!(offers("0.3.0-beta.1", "0.2.4", true));
        assert!(!offers("0.3.0-beta.1", "0.2.4", false));
        assert!(offers("0.3.0-beta.1", "0.3.0", false));
        assert!(!offers("0.3.0", "0.2.4", true));
        assert!(!offers("0.2.4", "0.2.4", true));
        assert!(ReleaseChannel::goes_back("0.3.0-beta.1", "0.2.4"));
        assert!(!ReleaseChannel::goes_back("0.3.0-beta.1", "0.3.0"));
    }

    #[test]
    fn beta_files_come_from_the_beta_channel_release()
    {
        assert_eq!(
            ReleaseChannel::beta_url("latest.json").as_str(),
            "https://github.com/Dav1d-Fn/Albedo/releases/download/beta-channel/latest.json"
        );
    }
}
