use crate::models::AppSettings;
use crate::utils::error::Result;
use directories::BaseDirs;
use std::fs;
use std::path::{Path, PathBuf};

pub struct SettingsService {
    settings_file_path: PathBuf,
    current: AppSettings,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_playlist_is_removed_and_explicit_timecode_is_preserved() {
        let path = std::env::temp_dir().join(format!("lumie-settings-{}.json", std::process::id()));
        fs::write(&path, r#"{"last_playlist_files":["old.mp4"],"time_display_format":"Timecode","show_playlist":false,"future_field":"keep"}"#).unwrap();

        let mut settings = SettingsService::load_from_path(&path).unwrap();
        assert_eq!(settings.time_display_format, "Frames");
        assert!(!settings.show_playlist);
        let migrated: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert!(migrated.get("last_playlist_files").is_none());
        assert_eq!(migrated["future_field"], "keep");

        settings.time_display_format = "Timecode".to_owned();
        SettingsService {
            settings_file_path: path.clone(),
            current: settings,
        }
        .save()
        .unwrap();
        assert_eq!(
            SettingsService::load_from_path(&path)
                .unwrap()
                .time_display_format,
            "Timecode"
        );
        assert!(
            !fs::read_to_string(&path)
                .unwrap()
                .contains("last_playlist_files")
        );
        fs::remove_file(path).unwrap();
    }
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

    fn load_from_path(path: &Path) -> Result<AppSettings> {
        if path.exists() {
            let content = fs::read_to_string(path)?;
            let mut json: serde_json::Value = serde_json::from_str(&content)?;
            let mut settings: AppSettings = serde_json::from_value(json.clone())?;
            if !matches!(settings.time_display_format.as_str(), "Frames" | "Timecode") {
                settings.time_display_format = "Frames".to_owned();
            }
            if let Some(object) = json.as_object_mut()
                && object.remove("last_playlist_files").is_some()
                && let Err(error) = Self::write_json(path, &serde_json::to_string_pretty(&json)?)
            {
                tracing::warn!(%error, "Could not remove the legacy playlist from settings");
            }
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
        Self::write_json(&self.settings_file_path, &json)?;
        Ok(())
    }

    fn write_json(path: &Path, json: &str) -> std::io::Result<()> {
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temporary, json)?;
        fs::rename(&temporary, path)
    }
}
