mod dsp;
mod vorbis;
mod wasapi;

use crate::models::SoundDefinition;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

pub use wasapi::WasapiAudioService;

/// Raised when a sound cannot be opened or when audio playback fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioError {
    Source(String),
    Device(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(message) | Self::Device(message) => f.write_str(message),
        }
    }
}

impl Error for AudioError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioEvent {
    /// Playback stopped from the audio thread. The string describes a failure, if any.
    Stopped(Option<String>),
}

pub type AudioEventHandler = Arc<dyn Fn(AudioEvent) + Send + Sync>;

pub trait AudioService: Send + Sync {
    fn set_event_handler(&self, handler: Option<AudioEventHandler>);
    fn set_master_volume(&self, volume: f32);
    fn set_sound_volume(&self, sound_id: &str, volume: f32);
    fn set_sound_enabled(&self, sound_id: &str, enabled: bool) -> Result<(), AudioError>;
    fn play(&self) -> Result<(), AudioError>;
    fn pause(&self);
}

/// Audio payload for one built-in sound, either embedded in the executable or read from disk.
#[derive(Clone)]
pub enum AudioData {
    Static(&'static [u8]),
    Shared(Arc<[u8]>),
}

impl AsRef<[u8]> for AudioData {
    fn as_ref(&self) -> &[u8] {
        match self {
            Self::Static(bytes) => bytes,
            Self::Shared(bytes) => bytes,
        }
    }
}

pub trait SoundSource: Send + Sync {
    fn load(&self, definition: &SoundDefinition) -> Result<AudioData, AudioError>;
}

/// Loads sound files from a directory, keeping the layout of the original asset folder.
pub struct FileSoundSource {
    directory: PathBuf,
}

impl FileSoundSource {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }
}

impl SoundSource for FileSoundSource {
    fn load(&self, definition: &SoundDefinition) -> Result<AudioData, AudioError> {
        let path = self.directory.join(definition.file_name);
        let bytes = fs::read(&path).map_err(|error| {
            AudioError::Source(format!("could not open {}: {error}", path.display()))
        })?;
        Ok(AudioData::Shared(bytes.into()))
    }
}

/// A source that yields interleaved stereo frames on demand.
pub(crate) trait FrameSource: Send {
    fn sample_rate(&self) -> u32;
    fn next_frame(&mut self) -> Result<[f32; 2], AudioError>;
}
