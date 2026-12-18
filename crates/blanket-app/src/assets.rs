use blanket_core::SoundDefinition;
use blanket_core::audio::{AudioData, AudioError, SoundSource};
use std::fs;
use std::path::PathBuf;

pub const APP_ICON: &[u8] = include_bytes!("../assets/AppIcon.ico");

/// Sound assets embedded in the executable so playback never depends on the working directory.
pub struct EmbeddedSounds;

impl SoundSource for EmbeddedSounds {
    fn load(&self, definition: &SoundDefinition) -> Result<AudioData, AudioError> {
        let bytes = match definition.id {
            "birds" => include_bytes!("../assets/sounds/birds.ogg").as_slice(),
            "boat" => include_bytes!("../assets/sounds/boat.ogg").as_slice(),
            "city" => include_bytes!("../assets/sounds/city.ogg").as_slice(),
            "coffee-shop" => include_bytes!("../assets/sounds/coffee-shop.ogg").as_slice(),
            "fireplace" => include_bytes!("../assets/sounds/fireplace.ogg").as_slice(),
            "pink-noise" => include_bytes!("../assets/sounds/pink-noise.ogg").as_slice(),
            "rain" => include_bytes!("../assets/sounds/rain.ogg").as_slice(),
            "summer-night" => include_bytes!("../assets/sounds/summer-night.ogg").as_slice(),
            "storm" => include_bytes!("../assets/sounds/storm.ogg").as_slice(),
            "stream" => include_bytes!("../assets/sounds/stream.ogg").as_slice(),
            "train" => include_bytes!("../assets/sounds/train.ogg").as_slice(),
            "waves" => include_bytes!("../assets/sounds/waves.ogg").as_slice(),
            "white-noise" => include_bytes!("../assets/sounds/white-noise.ogg").as_slice(),
            "wind" => include_bytes!("../assets/sounds/wind.ogg").as_slice(),
            other => {
                return Err(AudioError::Source(format!("unknown sound '{other}'")));
            }
        };
        Ok(AudioData::Static(bytes))
    }
}

pub fn icon_svg(sound_id: &str) -> &'static [u8] {
    match sound_id {
        "birds" => include_bytes!("../assets/icons/blanket-birds-symbolic.svg"),
        "boat" => include_bytes!("../assets/icons/blanket-boat-symbolic.svg"),
        "city" => include_bytes!("../assets/icons/blanket-city-symbolic.svg"),
        "coffee-shop" => include_bytes!("../assets/icons/blanket-coffee-shop-symbolic.svg"),
        "fireplace" => include_bytes!("../assets/icons/blanket-fireplace-symbolic.svg"),
        "pink-noise" => include_bytes!("../assets/icons/blanket-pink-noise-symbolic.svg"),
        "rain" => include_bytes!("../assets/icons/blanket-rain-symbolic.svg"),
        "summer-night" => include_bytes!("../assets/icons/blanket-summer-night-symbolic.svg"),
        "storm" => include_bytes!("../assets/icons/blanket-storm-symbolic.svg"),
        "stream" => include_bytes!("../assets/icons/blanket-stream-symbolic.svg"),
        "train" => include_bytes!("../assets/icons/blanket-train-symbolic.svg"),
        "waves" => include_bytes!("../assets/icons/blanket-waves-symbolic.svg"),
        "white-noise" => include_bytes!("../assets/icons/blanket-white-noise-symbolic.svg"),
        "wind" => include_bytes!("../assets/icons/blanket-wind-symbolic.svg"),
        _ => include_bytes!("../assets/icons/blanket-white-noise-symbolic.svg"),
    }
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Blanket")
}

/// Writes the tray/window icon to a stable path and returns it. Windows icon APIs need a file.
pub fn ensure_icon_file() -> PathBuf {
    let path = data_dir().join("AppIcon.ico");
    let current = fs::read(&path).ok();
    if current.as_deref() != Some(APP_ICON) {
        let _ = fs::create_dir_all(data_dir());
        let _ = fs::write(&path, APP_ICON);
    }
    if path.exists() {
        path
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("AppIcon.ico")
    }
}
