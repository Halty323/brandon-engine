//! The editor's own settings, kept between runs in the user's settings
//! folder (`~/.config/brandon/editor.ron` on Linux), not in the game.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Let the wallpaper show through the game's screen in the viewport,
    /// instead of filling it with the game's background colour.
    pub see_through_scene: bool,
}

impl Settings {
    /// Reads the saved settings, or the defaults if there are none yet or
    /// the file cannot be read.
    pub fn load() -> Self {
        let Some(path) = path() else {
            return Settings::default();
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).unwrap_or_else(|error| {
                log::warn!(
                    "ignoring the editor settings in {}: {error}",
                    path.display()
                );
                Settings::default()
            }),
            Err(_) => Settings::default(),
        }
    }

    /// Writes the settings for the next run.
    pub fn save(&self) -> Result<(), String> {
        let path = path().ok_or("there is no settings folder for this user")?;
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, self.to_text()).map_err(|e| e.to_string())
    }

    fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    fn to_text(&self) -> String {
        let header =
            "// The Brandon editor's settings. Changed from the editor's Settings button.\n";
        let body = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())
            .unwrap_or_else(|_| "()".to_string());
        format!("{header}{body}\n")
    }
}

/// Where the settings live: `BRANDON_EDITOR_SETTINGS` if set, otherwise the
/// platform's usual folder for application settings.
fn path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("BRANDON_EDITOR_SETTINGS").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(path));
    }
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let folder = if cfg!(windows) {
        var("APPDATA")?
    } else if cfg!(target_os = "macos") {
        var("HOME")?.join("Library/Application Support")
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|home| home.join(".config")))?
    };
    Some(folder.join("brandon").join("editor.ron"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scene_is_opaque_by_default() {
        assert!(!Settings::default().see_through_scene);
    }

    #[test]
    fn settings_survive_saving() {
        let settings = Settings {
            see_through_scene: true,
        };
        assert_eq!(Settings::parse(&settings.to_text()), Ok(settings));
    }

    #[test]
    fn missing_and_unknown_settings_are_fine() {
        assert_eq!(Settings::parse("()"), Ok(Settings::default()));
        assert_eq!(
            Settings::parse("(see_through_scene: true, from_a_newer_editor: 3)"),
            Ok(Settings {
                see_through_scene: true
            })
        );
    }
}
