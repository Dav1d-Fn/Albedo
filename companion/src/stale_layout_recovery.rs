use std::time::{Duration, Instant};

use crate::companion_config::CompanionConfig;
use crate::login_session::LoginSession;
use crate::stream_display_switcher::StreamDisplaySwitcher;
use crate::sunshine_client::SunshineClient;

/// What Sunshine said when asked which app it runs.
#[derive(Debug, PartialEq)]
pub enum SunshineState
{
    Idle,
    RunningApp(String),
    Unreachable,
}

#[derive(Debug, PartialEq)]
enum RecoveryDecision
{
    NothingSaved,
    /// Saved after this login started: a stream of this login, never cut off by a shutdown.
    KeepForThisLogin,
    /// A stream is on or paused: its layout stays until its own undo.
    KeepForRunningApp,
    /// Sunshine starts at login too; ask again in a moment.
    WaitForSunshine,
    Restore,
}

/// `albedo-companion display --recover-stale`, run once at login (systemd user unit
/// `albedo-display-recovery.service` from pc-setup/install.sh, and the tray app on start).
/// When the PC was shut down during a stream, Sunshine's undo never ran: the saved layout is still
/// there and KWin brings the stream layout back with the next boot. Only a layout saved before
/// this login started counts; with no app running in Sunshine no stream can need it, so it is put
/// back (step by step, with the switcher's checks after every step). Monitors Albedo put into DDC
/// standby for that stream stay dark through the reboot (the monitor keeps it), so the same check
/// wakes every one in the switcher's standby marker, also when no layout was left.
pub struct StaleLayoutRecovery
{
    switcher: StreamDisplaySwitcher,
}

impl StaleLayoutRecovery
{
    /// How long the desktop may take to answer after login.
    const DESKTOP_WAIT: Duration = Duration::from_secs(60);
    /// KWin applies its stored output config right at start; a moment for it to settle.
    const DESKTOP_SETTLE: Duration = Duration::from_secs(3);
    /// How long to wait for Sunshine to answer; it starts with the session as well.
    const SUNSHINE_WAIT: Duration = Duration::from_secs(120);
    const RETRY_INTERVAL: Duration = Duration::from_secs(5);

    pub fn new(switcher: StreamDisplaySwitcher) -> StaleLayoutRecovery
    {
        StaleLayoutRecovery { switcher }
    }

    /// For the tray app: the same check on its own thread, without a dry run.
    pub fn run_in_background()
    {
        std::thread::spawn(||
        {
            if !Self::has_stream_state()
            {
                return;
            }
            match <dyn crate::display_backend::DisplayBackend>::for_this_desktop()
            {
                Ok(backend) =>
                {
                    StaleLayoutRecovery::new(StreamDisplaySwitcher::new(backend, false)).run();
                }
                Err(message) => StreamDisplaySwitcher::log(&format!("recover-stale: {}, nothing changed", message)),
            }
        });
    }

    /// The process exit code: 0 also when there was nothing to do or the layout is kept.
    pub fn run(&self) -> i32
    {
        if !Self::has_stream_state()
        {
            println!("recover-stale: no saved layout and no monitor in standby, nothing to do");
            return 0;
        }
        StreamDisplaySwitcher::log("recover-stale: a saved layout or a monitor in standby is still there, checking whether a stream needs it");
        if !self.wait_for_desktop()
        {
            StreamDisplaySwitcher::log(&format!("recover-stale: the desktop didn't answer within {} s, nothing changed", Self::DESKTOP_WAIT.as_secs()));
            return 1;
        }

        if !Self::saved_before_login()
        {
            StreamDisplaySwitcher::log("recover-stale: the layout was saved during this login, a stream of it owns it, nothing changed");
            return 0;
        }

        let sunshine = SunshineClient::new(CompanionConfig::load_or_create().unwrap_or_else(|_| Self::default_config()));
        let started = Instant::now();
        while Self::decide(true, true, &Self::ask(&sunshine), started.elapsed() >= Self::SUNSHINE_WAIT) == RecoveryDecision::WaitForSunshine
        {
            std::thread::sleep(Self::RETRY_INTERVAL);
        }

        // Decided again under the lock: a stream may have started or ended meanwhile.
        let _lock = StreamDisplaySwitcher::lock_layout_changes();
        let sunshine_state = Self::ask(&sunshine);
        match Self::decide(Self::has_stream_state(), Self::saved_before_login(), &sunshine_state, true)
        {
            RecoveryDecision::NothingSaved =>
            {
                StreamDisplaySwitcher::log("recover-stale: the layout was put back meanwhile, nothing to do");
                0
            }
            RecoveryDecision::KeepForThisLogin =>
            {
                StreamDisplaySwitcher::log("recover-stale: a stream of this login saved a new layout meanwhile, nothing changed");
                0
            }
            RecoveryDecision::KeepForRunningApp | RecoveryDecision::WaitForSunshine =>
            {
                StreamDisplaySwitcher::log(&format!("recover-stale: Sunshine runs an app ({:?}), keeping the stream layout", sunshine_state));
                0
            }
            RecoveryDecision::Restore =>
            {
                let reason = if sunshine_state == SunshineState::Unreachable
                {
                    format!("Sunshine didn't answer within {} s, so no stream is on", Self::SUNSHINE_WAIT.as_secs())
                }
                else
                {
                    "Sunshine runs no app".to_string()
                };
                StreamDisplaySwitcher::log(&format!("recover-stale: {}, putting the saved layout back and waking monitors in standby", reason));
                // restore() wakes the monitors it kept on; the marker holds any it couldn't see.
                let result = self.switcher.restore();
                self.switcher.wake_marked_monitors();
                match result
                {
                    Ok(()) => 0,
                    Err(message) =>
                    {
                        StreamDisplaySwitcher::log(&format!("recover-stale: {}", message));
                        1
                    }
                }
            }
        }
    }

    /// The whole rule; `sunshine_wait_over` once Sunshine had its time to start.
    fn decide(has_saved_layout: bool, saved_before_login: bool, sunshine: &SunshineState, sunshine_wait_over: bool) -> RecoveryDecision
    {
        if !has_saved_layout
        {
            return RecoveryDecision::NothingSaved;
        }
        if !saved_before_login
        {
            return RecoveryDecision::KeepForThisLogin;
        }
        match sunshine
        {
            SunshineState::RunningApp(_) => RecoveryDecision::KeepForRunningApp,
            SunshineState::Idle => RecoveryDecision::Restore,
            SunshineState::Unreachable if sunshine_wait_over => RecoveryDecision::Restore,
            SunshineState::Unreachable => RecoveryDecision::WaitForSunshine,
        }
    }

    /// A stream left something behind: its saved layout or a monitor in DDC standby.
    fn has_stream_state() -> bool
    {
        StreamDisplaySwitcher::has_saved_layout() || StreamDisplaySwitcher::has_standby_marker()
    }

    /// Unknown times (no /proc) leave the decision to Sunshine alone. The saved layout's time
    /// counts first, the standby marker's when no layout was left.
    fn saved_before_login() -> bool
    {
        let saved_time = StreamDisplaySwitcher::saved_layout_time().or_else(StreamDisplaySwitcher::standby_marker_time);
        match (saved_time, LoginSession::start_time())
        {
            (Some(saved_time), Some(login_time)) => saved_time < login_time,
            _ => true,
        }
    }

    fn ask(sunshine: &SunshineClient) -> SunshineState
    {
        match sunshine.running_app_id()
        {
            Ok(Some(app_id)) => SunshineState::RunningApp(app_id),
            Ok(None) => SunshineState::Idle,
            Err(_) => SunshineState::Unreachable,
        }
    }

    fn wait_for_desktop(&self) -> bool
    {
        let started = Instant::now();
        while !self.switcher.desktop_answers()
        {
            if started.elapsed() > Self::DESKTOP_WAIT
            {
                return false;
            }
            std::thread::sleep(Self::RETRY_INTERVAL);
        }
        std::thread::sleep(Self::DESKTOP_SETTLE);
        true
    }

    fn default_config() -> CompanionConfig
    {
        CompanionConfig { port: 47995, sunshine_url: "https://localhost:47990".into(), sunshine_user: String::new(), sunshine_password: String::new(), steam_grid_db_key: String::new() }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn restores_only_an_old_layout_without_a_running_app()
    {
        let running = SunshineState::RunningApp("881448767".into());
        let unreachable = SunshineState::Unreachable;
        let idle = SunshineState::Idle;
        assert_eq!(StaleLayoutRecovery::decide(false, true, &idle, false), RecoveryDecision::NothingSaved);
        assert_eq!(StaleLayoutRecovery::decide(false, false, &running, true), RecoveryDecision::NothingSaved);
        assert_eq!(StaleLayoutRecovery::decide(true, true, &idle, false), RecoveryDecision::Restore);
        assert_eq!(StaleLayoutRecovery::decide(true, true, &running, false), RecoveryDecision::KeepForRunningApp);
        assert_eq!(StaleLayoutRecovery::decide(true, true, &running, true), RecoveryDecision::KeepForRunningApp);
        assert_eq!(StaleLayoutRecovery::decide(true, true, &unreachable, false), RecoveryDecision::WaitForSunshine);
        assert_eq!(StaleLayoutRecovery::decide(true, true, &unreachable, true), RecoveryDecision::Restore);
        // Saved during this login: kept whatever Sunshine says.
        assert_eq!(StaleLayoutRecovery::decide(true, false, &idle, true), RecoveryDecision::KeepForThisLogin);
        assert_eq!(StaleLayoutRecovery::decide(true, false, &unreachable, true), RecoveryDecision::KeepForThisLogin);
        assert_eq!(StaleLayoutRecovery::decide(true, false, &running, true), RecoveryDecision::KeepForThisLogin);
    }
}
