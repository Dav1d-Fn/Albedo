use serde_json::Value;

use crate::display_mode::DisplayMode;
use crate::display_output::DisplayOutput;
use crate::display_step::DisplayStep;
use crate::gnome_display_backend::GnomeDisplayBackend;
use crate::kde_display_backend::KdeDisplayBackend;
use crate::request_language::RequestLanguage;

/// The one place that knows how a desktop lists its outputs and modes, switches them and puts
/// them back: KDE Plasma (kscreen-doctor) and GNOME (mutter's D-Bus DisplayConfig through
/// busctl). wlroots (`wlr-randr`) or X11 (`xrandr`) would each be one more file implementing
/// this trait, picked in `for_this_desktop`.
///
/// Steps are returned as argument lists (program first) instead of being run right away, so a
/// dry run can print exactly what would happen; `StreamDisplaySwitcher` runs them one by one.
pub trait DisplayBackend
{
    /// Short name for the API and the log, e.g. "kde".
    fn name(&self) -> &'static str;

    /// The current layout in the backend's own form. It is saved before a switch and handed
    /// back to `restore_commands` afterwards.
    fn read_layout(&self) -> Result<Value, String>;

    fn outputs(&self, layout: &Value) -> Vec<DisplayOutput>;

    /// Steps that turn `output` on in `mode` as the primary monitor and every other output off,
    /// except `kept`, which stays on right of it (the game and cursor stay on the stream output).
    /// The first step only turns the stream output on, the others go off after it.
    /// `layout` is what `outputs` was read from (a backend that always sets the whole
    /// configuration, like GNOME's, needs the positions and scales in it).
    fn show_only_steps(&self, layout: &Value, output: &DisplayOutput, mode: &DisplayMode, outputs: &[DisplayOutput], kept: Option<&DisplayOutput>) -> Vec<DisplayStep>;

    /// Only changes the mode of `output`, everything else stays.
    fn set_mode_steps(&self, layout: &Value, output: &DisplayOutput, mode: &DisplayMode) -> Vec<DisplayStep>;

    /// Steps that put the `saved` layout back, matched against the `live` one (outputs may have
    /// come or gone): the saved monitors come on first, the stream output goes off after them.
    fn restore_steps(&self, saved: &Value, live: &Value) -> Result<Vec<DisplayStep>, String>;

    /// Commands to run before a switch (e.g. pause programs known to deadlock the desktop while
    /// monitors change) and after the restore (start them again). Failures there don't matter.
    fn before_switch_commands(&self) -> Vec<Vec<String>>
    {
        Vec::new()
    }

    fn after_restore_commands(&self) -> Vec<Vec<String>>
    {
        Vec::new()
    }

    /// Commands after a switch that kept a second monitor on (dark) next to `stream_output`:
    /// windows must still open on the stream output only. Undone by `after_restore_commands`.
    fn keep_windows_on_commands(&self, _stream_output: &str) -> Vec<Vec<String>>
    {
        Vec::new()
    }

    fn run(&self, command: &[String]) -> Result<(), String>;
}

impl dyn DisplayBackend
{
    /// The backend of the desktop this PC runs, an error when there is none for it yet.
    pub fn for_this_desktop() -> Result<Box<dyn DisplayBackend>, String>
    {
        // Sunshine's service doesn't always have XDG_CURRENT_DESKTOP, so what runs decides.
        // GNOME first: kscreen-doctor can be installed on a GNOME PC too, mutter's D-Bus
        // service only answers when GNOME runs.
        if GnomeDisplayBackend::is_running()
        {
            return Ok(Box::new(GnomeDisplayBackend));
        }
        if Self::program_exists("kscreen-doctor")
        {
            return Ok(Box::new(KdeDisplayBackend));
        }
        Err(RequestLanguage::pick(
            "Bildschirme umschalten geht bisher nur unter KDE Plasma und GNOME (weder kscreen-doctor noch mutter gefunden)",
            "Switching monitors only works on KDE Plasma and GNOME so far (neither kscreen-doctor nor mutter found)",
        ))
    }

    /// XDG_RUNTIME_DIR, which Sunshine's service and the companion's user service may lack;
    /// desktop tools find the Wayland socket and the session bus there.
    pub fn runtime_directory() -> String
    {
        if let Ok(directory) = std::env::var("XDG_RUNTIME_DIR")
        {
            return directory;
        }
        let user_id = crate::host_environment::HostEnvironment::command("id")
            .arg("-u")
            .output()
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
            .unwrap_or_else(|_| "1000".into());
        format!("/run/user/{}", user_id)
    }

    fn program_exists(program: &str) -> bool
    {
        let search_path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&search_path).any(|directory| directory.join(program).is_file())
    }
}
