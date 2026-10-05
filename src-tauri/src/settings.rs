use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    #[default]
    Clicky,
    Tactile,
    Deep,
    Cream,
    Topre,
    Buckling,
    Alpaca,
    BlueAlps,
    RedInk,
    MxBlack,
    MxBrown,
    Turquoise,
    MxBlue,
}
impl Preset {
    pub fn index(self) -> usize {
        match self {
            Self::Clicky => 0,
            Self::Tactile => 1,
            Self::Deep => 2,
            Self::Cream => 3,
            Self::Topre => 4,
            Self::Buckling => 5,
            Self::Alpaca => 6,
            Self::BlueAlps => 7,
            Self::RedInk => 8,
            Self::MxBlack => 9,
            Self::MxBrown => 10,
            Self::Turquoise => 11,
            Self::MxBlue => 12,
        }
    }
}
pub const PRESET_COUNT: usize = 13;
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub preset: Preset,
    pub volume: u32,
    pub launch_at_login: bool,
    pub theme: Theme,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            preset: Preset::Clicky,
            volume: 40,
            launch_at_login: false,
            theme: Theme::System,
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        if self.volume > 100 {
            Err("Volume must be between 0 and 100.".into())
        } else {
            Ok(())
        }
    }
}
pub fn load(path: &Path) -> (Settings, Option<String>) {
    if !path.exists() {
        return (Settings::default(), None);
    }
    let result = fs::read(path)
        .map_err(|e| e.to_string())
        .and_then(|s| serde_json::from_slice::<Settings>(&s).map_err(|e| e.to_string()))
        .and_then(|s| {
            s.validate()?;
            Ok(s)
        });
    match result { Ok(s)=>(s,None),Err(_)=>(Settings::default(),Some("Saved preferences could not be read. Defaults are active; the old file is preserved until you save a change.".into())) }
}
pub fn save(path: &Path, settings: &Settings) -> Result<(), String> {
    settings.validate()?;
    let parent = path.parent().ok_or("Missing settings directory")?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("Could not create preferences directory: {e}"))?;
    let bytes = serde_json::to_vec_pretty(settings).map_err(|e| e.to_string())?;
    let temp = path.with_extension("json.tmp");
    let write = || -> std::io::Result<()> {
        let mut f = fs::File::create(&temp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        // MoveFileExW replacement semantics via std::fs::rename on Windows.
        fs::rename(&temp, path)?;
        Ok(())
    };
    if let Err(e) = write() {
        let _ = fs::remove_file(&temp);
        return Err(format!("Could not save preferences: {e}"));
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_validation() {
        assert_eq!(Settings::default().volume, 40);
        assert!(Settings {
            volume: 101,
            ..Settings::default()
        }
        .validate()
        .is_err());
        assert!(serde_json::from_str::<Settings>(r#"{"preset":"other"}"#).is_err());
        assert!(serde_json::from_str::<Settings>(r#"{"theme":"other"}"#).is_err());
    }
    #[test]
    fn old_preferences_keep_sound_choices_and_default_to_system_theme() {
        let settings: Settings = serde_json::from_str(
            r#"{"enabled":true,"preset":"deep","volume":70,"launchAtLogin":false}"#,
        )
        .unwrap();
        assert_eq!(settings.theme, Theme::System);
        assert_eq!(settings.preset, Preset::Deep);
        assert_eq!(settings.volume, 70);
        for preset in [
            Preset::Clicky,
            Preset::Tactile,
            Preset::Deep,
            Preset::Cream,
            Preset::Topre,
            Preset::Buckling,
            Preset::Alpaca,
            Preset::BlueAlps,
            Preset::RedInk,
            Preset::MxBlack,
            Preset::MxBrown,
            Preset::Turquoise,
            Preset::MxBlue,
        ] {
            for theme in [Theme::System, Theme::Light, Theme::Dark] {
                let settings = Settings {
                    preset,
                    theme,
                    ..Settings::default()
                };
                let bytes = serde_json::to_vec(&settings).unwrap();
                assert_eq!(
                    serde_json::from_slice::<Settings>(&bytes).unwrap(),
                    settings
                );
            }
        }
    }
    #[test]
    fn preferences_roundtrip_and_corruption() {
        let dir = std::env::temp_dir().join(format!("ckcs-settings-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let s = Settings {
            enabled: false,
            preset: Preset::Deep,
            volume: 72,
            launch_at_login: false,
            theme: Theme::Dark,
        };
        save(&path, &s).unwrap();
        assert_eq!(load(&path), (s.clone(), None));
        save(&path, &Settings::default()).unwrap();
        assert_eq!(load(&path).0, Settings::default());
        fs::write(&path, b"broken").unwrap();
        assert!(load(&path).1.is_some());
        assert_eq!(fs::read(&path).unwrap(), b"broken");
        fs::remove_dir_all(dir).unwrap();
    }
}
