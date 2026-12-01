use std::{error::Error, fs, path::PathBuf};

use crate::settings::settings::Settings;

pub struct SettingsStorage {
    settings_path: PathBuf,
}

impl SettingsStorage {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            settings_path: path.into(),
        }
    }

    pub fn load_settings(&self) -> Result<Settings, Box<dyn Error>> {
        if !self.settings_path.exists() {
            return Ok(Settings::default());
        }

        let contents = fs::read_to_string(&self.settings_path)?;
        let settings: Settings = serde_json::from_str(&contents)?;

        Ok(settings)
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), Box<dyn Error>> {
        if let Some(parent) = self.settings_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(settings)?;
        fs::write(&self.settings_path, json)?;

        Ok(())
    }
}