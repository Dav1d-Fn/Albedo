use std::os::unix::fs::MetadataExt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// When the current desktop login started: the start of this user's oldest compositor process
/// (KWin's wrapper survives KWin restarts), else the boot time. A layout saved after that belongs
/// to a stream of this login, never to one a shutdown cut off.
pub struct LoginSession;

impl LoginSession
{
    /// Compositor process names as /proc/<pid>/comm shows them (cut to 15 characters).
    const COMPOSITOR_NAMES: [&'static str; 2] = ["kwin_wayland", "gnome-shell"];

    pub fn start_time() -> Option<SystemTime>
    {
        let boot_seconds = Self::boot_seconds()?;
        let compositor_ticks = Self::oldest_compositor_start_ticks();
        let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as u64;
        let seconds_after_boot = compositor_ticks.map(|ticks| ticks / ticks_per_second).unwrap_or(0);
        Some(UNIX_EPOCH + Duration::from_secs(boot_seconds + seconds_after_boot))
    }

    /// `btime` from /proc/stat: the boot time in seconds since the epoch.
    fn boot_seconds() -> Option<u64>
    {
        let stat_text = std::fs::read_to_string("/proc/stat").ok()?;
        stat_text
            .lines()
            .find_map(|line| line.strip_prefix("btime "))
            .and_then(|value| value.trim().parse().ok())
    }

    /// Start of this user's oldest compositor process, in clock ticks after boot.
    fn oldest_compositor_start_ticks() -> Option<u64>
    {
        let user_id = unsafe { libc::getuid() };
        let process_directories = std::fs::read_dir("/proc").ok()?;
        process_directories
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.metadata().map(|metadata| metadata.uid() == user_id).unwrap_or(false))
            .filter(|entry|
            {
                let process_name = std::fs::read_to_string(entry.path().join("comm")).unwrap_or_default();
                Self::COMPOSITOR_NAMES.iter().any(|name| process_name.trim().starts_with(name))
            })
            .filter_map(|entry| std::fs::read_to_string(entry.path().join("stat")).ok())
            .filter_map(|stat_text| Self::start_ticks(&stat_text))
            .min()
    }

    /// Field 22 (starttime) of /proc/<pid>/stat; counted after the name's ")", which may hold spaces.
    fn start_ticks(stat_text: &str) -> Option<u64>
    {
        let after_name = &stat_text[stat_text.rfind(')')? + 1..];
        // after_name starts with field 3 (state), so starttime is its 20th value.
        after_name.split_whitespace().nth(19)?.parse().ok()
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn reads_the_start_from_a_stat_line()
    {
        let stat_text = "3366 (kwin wayland) S 3357 3357 3357 0 -1 4194560 1 2 3 4 5 6 7 8 20 0 30 0 2217 123 456";
        assert_eq!(LoginSession::start_ticks(stat_text), Some(2217));
        assert_eq!(LoginSession::start_ticks("garbage"), None);
    }

    #[test]
    fn the_login_started_before_now()
    {
        let login_time = LoginSession::start_time().expect("/proc/stat has btime");
        assert!(login_time <= SystemTime::now());
        println!("login started {:?} after the epoch", login_time.duration_since(UNIX_EPOCH).unwrap());
    }
}
