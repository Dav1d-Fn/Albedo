use std::fs;
use std::path::PathBuf;

/// Whether the PC app also takes beta releases ("beta" or "release") in
/// ~/.config/albedo-companion/update-channel, a plain file for the same reason as `LanguageSettingFile`.
pub struct BetaSettingFile;

impl BetaSettingFile
{
    fn path() -> PathBuf
    {
        let home_directory = std::env::var("HOME").unwrap_or_else(|_| "/root".into());
        PathBuf::from(home_directory).join(".config/albedo-companion/update-channel")
    }

    /// False when nothing (or nothing known) was stored.
    pub fn load() -> bool
    {
        fs::read_to_string(Self::path()).unwrap_or_default().trim() == "beta"
    }

    pub fn save(beta: bool) -> Result<(), String>
    {
        let file_path = Self::path();
        if let Some(directory) = file_path.parent()
        {
            fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        }
        let channel = if beta { "beta" } else { "release" };
        fs::write(&file_path, format!("{}\n", channel)).map_err(|error| error.to_string())
    }
}
