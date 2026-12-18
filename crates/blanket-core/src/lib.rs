//! Domain models, state persistence, audio mixing and application state for Blanket.

pub mod audio;
pub mod builtin;
pub mod controller;
pub mod models;
pub mod state;

pub use audio::{AudioError, AudioEvent, AudioService, WasapiAudioService};
pub use builtin::BUILT_IN_SOUNDS;
pub use controller::{AppController, AppSnapshot, SharedController, SoundView};
pub use models::{AppState, Backdrop, SoundDefinition, SoundState, Theme};
pub use state::{JsonStateStore, StateStore};
