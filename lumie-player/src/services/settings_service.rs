use std::fs;
use std::path::PathBuf;
use directories::BaseDirs;
use crate::models::AppSettings;
use crate::utils::error::Result;

pub struct SettingsService {
    settings_file_path: PathBuf,
    current: AppSettings,
}

impl SettingsService {
    pub fn new() -> Self {
        let app_dir = BaseDirs::new()
            .map(|dirs| dirs.config_dir().join("WindowsVideoPreview"))
            .unwrap_or_else(|| PathBuf::from("./config"));

        let _ = fs::create_dir_all(&app_dir);
        let settings_file_path = app_dir.join("settings.json");

        let current = Self::load_from_path(&settings_file_path).unwrap_or_default();

        Self {
            settings_file_path,
            current,
        }
    }

    fn load_from_path(path: &PathBuf) -> Result<AppSettings> {
        if path.exists() {
            let content = fs::read_to_string(path)?;
            let settings: AppSettings = serde_json::from_str(&content)?;
            return Ok(settings);
        }
        Ok(AppSettings::default())
    }

    pub fn current(&self) -> &AppSettings {
        &self.current
    }

    pub fn current_mut(&mut self) -> &mut AppSettings {
        &mut self.current
    }

    pub fn save(&self) -> Result<()> {
        let json = serde_json::to_string_pretty(&self.current)?;
        fs::write(&self.settings_file_path, json)?;
        Ok(())
    }
}
