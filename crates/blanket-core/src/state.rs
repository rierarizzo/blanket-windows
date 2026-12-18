use crate::models::{AppState, CURRENT_SCHEMA_VERSION, PersistedAppState, SoundState};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub trait StateStore {
    fn load(&self) -> AppState;
    fn save(&self, state: &AppState) -> io::Result<()>;
}

pub struct JsonStateStore {
    file_path: PathBuf,
    lock: Mutex<()>,
}

impl JsonStateStore {
    pub fn new(file_path: impl Into<PathBuf>) -> Self {
        Self {
            file_path: file_path.into(),
            lock: Mutex::new(()),
        }
    }
}

impl StateStore for JsonStateStore {
    fn load(&self) -> AppState {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        if !self.file_path.exists() {
            return AppState::default();
        }
        let text = match fs::read_to_string(&self.file_path) {
            Ok(text) => text,
            Err(_) => return AppState::default(),
        };
        let persisted: PersistedAppState = match serde_json::from_str(&text) {
            Ok(state) => state,
            Err(_) => return AppState::default(),
        };
        if persisted.schema_version != CURRENT_SCHEMA_VERSION {
            return AppState::default();
        }
        AppState {
            schema_version: CURRENT_SCHEMA_VERSION,
            master_volume: persisted.master_volume,
            theme: persisted.theme,
            backdrop: persisted.backdrop,
            sounds: persisted
                .sounds
                .into_iter()
                .map(|(id, sound)| {
                    (
                        id,
                        SoundState {
                            is_enabled: sound.is_enabled,
                            volume: sound.volume,
                        },
                    )
                })
                .collect(),
        }
        .normalized()
    }

    fn save(&self, state: &AppState) -> io::Result<()> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let persisted = PersistedAppState {
            schema_version: CURRENT_SCHEMA_VERSION,
            master_volume: state.master_volume.clamp(0.0, 1.0),
            theme: state.theme,
            backdrop: state.backdrop,
            sounds: state
                .sounds
                .iter()
                .map(|(id, sound)| {
                    (
                        id.clone(),
                        crate::models::PersistedSoundState {
                            is_enabled: sound.is_enabled,
                            volume: sound.volume.clamp(0.0, 1.0),
                        },
                    )
                })
                .collect(),
        };
        if let Some(parent) = self.file_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&persisted).map_err(io::Error::other)?;
        let temp_path = unique_temp_path(&self.file_path);
        let result = (|| {
            fs::write(&temp_path, json)?;
            fs::rename(&temp_path, &self.file_path)
        })();
        let _ = fs::remove_file(&temp_path);
        result
    }
}

fn unique_temp_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", uuid_like()));
    path.with_file_name(name)
}

fn uuid_like() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "{:x}{:x}{:x}",
        nanos,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

pub fn default_state_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Blanket").join("state.json")
}
