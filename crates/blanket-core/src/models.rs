use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Static metadata for one built-in sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundDefinition {
    pub id: &'static str,
    pub title: &'static str,
    pub file_name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundState {
    pub is_enabled: bool,
    pub volume: f32,
}

impl Default for SoundState {
    fn default() -> Self {
        Self {
            is_enabled: false,
            volume: 0.5,
        }
    }
}

impl SoundState {
    pub fn normalized(self) -> Self {
        Self {
            is_enabled: self.is_enabled,
            volume: self.volume.clamp(0.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Backdrop {
    #[default]
    #[serde(rename = "Mica", alias = "MicaAlt")]
    Mica,
    #[serde(rename = "Solid")]
    Solid,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    #[serde(rename = "System")]
    System,
    #[serde(rename = "Light")]
    Light,
    #[serde(rename = "Dark")]
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedSoundState {
    pub is_enabled: bool,
    pub volume: f32,
}

impl Default for PersistedSoundState {
    fn default() -> Self {
        Self {
            is_enabled: false,
            volume: 0.5,
        }
    }
}

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedAppState {
    pub schema_version: u32,
    pub master_volume: f32,
    pub theme: Theme,
    pub backdrop: Backdrop,
    pub sounds: HashMap<String, PersistedSoundState>,
}

impl Default for PersistedAppState {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            master_volume: 0.7,
            theme: Theme::System,
            backdrop: Backdrop::Mica,
            sounds: HashMap::new(),
        }
    }
}

/// In-memory application state.
#[derive(Clone, Debug, PartialEq)]
pub struct AppState {
    pub schema_version: u32,
    pub master_volume: f32,
    pub theme: Theme,
    pub backdrop: Backdrop,
    pub sounds: HashMap<String, SoundState>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            master_volume: 0.7,
            theme: Theme::System,
            backdrop: Backdrop::Mica,
            sounds: HashMap::new(),
        }
    }
}

impl AppState {
    pub fn normalized(self) -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            master_volume: self.master_volume.clamp(0.0, 1.0),
            theme: self.theme,
            backdrop: self.backdrop,
            sounds: self
                .sounds
                .into_iter()
                .map(|(id, sound)| (id, sound.normalized()))
                .collect(),
        }
    }
}
