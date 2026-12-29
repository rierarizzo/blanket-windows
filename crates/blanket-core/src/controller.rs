use crate::audio::{AudioEvent, AudioService};
use crate::models::{AppState, Backdrop, SoundDefinition, Theme};
use crate::state::StateStore;
use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct SoundView {
    pub id: &'static str,
    pub title: &'static str,
    pub is_enabled: bool,
    pub volume: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppSnapshot {
    pub sounds: Vec<SoundView>,
    pub master_volume: f32,
    pub is_playing: bool,
    pub has_active_sounds: bool,
    pub error: Option<String>,
    pub theme: Theme,
    pub backdrop: Backdrop,
}

impl AppSnapshot {
    pub fn has_error(&self) -> bool {
        self.error
            .as_deref()
            .is_some_and(|message| !message.is_empty())
    }
}

/// Shared handle used by the application root (tray) and the main window component.
#[derive(Clone)]
pub struct SharedController(Rc<RefCell<AppController>>);

impl SharedController {
    pub fn new(controller: AppController) -> Self {
        Self(Rc::new(RefCell::new(controller)))
    }

    pub fn borrow(&self) -> Ref<'_, AppController> {
        self.0.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<'_, AppController> {
        self.0.borrow_mut()
    }
}

impl PartialEq for SharedController {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

pub struct AppController {
    definitions: &'static [SoundDefinition],
    audio: Arc<dyn AudioService>,
    store: Box<dyn StateStore>,
    state: AppState,
    is_playing: bool,
    error: Option<String>,
    save_error: Option<String>,
}

impl Drop for AppController {
    fn drop(&mut self) {
        self.save();
    }
}

impl AppController {
    pub fn new(
        definitions: &'static [SoundDefinition],
        audio: Arc<dyn AudioService>,
        store: Box<dyn StateStore>,
    ) -> Self {
        let mut state = store.load().normalized();
        state
            .sounds
            .retain(|id, _| definitions.iter().any(|definition| definition.id == id));
        let mut controller = Self {
            definitions,
            audio,
            store,
            state,
            is_playing: false,
            error: None,
            save_error: None,
        };
        controller.initialize();
        controller
    }

    pub fn definitions(&self) -> &'static [SoundDefinition] {
        self.definitions
    }

    pub fn audio(&self) -> Arc<dyn AudioService> {
        Arc::clone(&self.audio)
    }

    pub fn snapshot(&self) -> AppSnapshot {
        let sounds = self
            .definitions
            .iter()
            .map(|definition| {
                let saved = self
                    .state
                    .sounds
                    .get(definition.id)
                    .copied()
                    .unwrap_or_default()
                    .normalized();
                SoundView {
                    id: definition.id,
                    title: definition.title,
                    is_enabled: saved.is_enabled,
                    volume: saved.volume,
                }
            })
            .collect();
        AppSnapshot {
            sounds,
            master_volume: self.state.master_volume,
            is_playing: self.is_playing,
            has_active_sounds: self.has_active_sounds(),
            error: self.error.clone().or_else(|| self.save_error.clone()),
            theme: self.state.theme,
            backdrop: self.state.backdrop,
        }
    }

    pub fn set_master_volume(&mut self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        if (self.state.master_volume - volume).abs() < f32::EPSILON {
            return;
        }
        self.state.master_volume = volume;
        self.audio.set_master_volume(volume);
        self.save();
    }

    pub fn set_sound_volume(&mut self, sound_id: &str, volume: f32) {
        if self.definition(sound_id).is_none() {
            return;
        }
        let volume = volume.clamp(0.0, 1.0);
        let entry = self.state.sounds.entry(sound_id.to_owned()).or_default();
        if (entry.volume - volume).abs() < f32::EPSILON {
            return;
        }
        entry.volume = volume;
        self.audio.set_sound_volume(sound_id, volume);
        self.save();
    }

    pub fn set_sound_enabled(&mut self, sound_id: &str, enabled: bool) {
        let Some(definition) = self.definition(sound_id) else {
            return;
        };
        let was_active = self.has_active_sounds();
        if enabled {
            if self.audio.set_sound_enabled(sound_id, true).is_err() {
                let entry = self.state.sounds.entry(sound_id.to_owned()).or_default();
                entry.is_enabled = false;
                self.error = Some(format!(
                    "'{}' could not be loaded. Reinstall the app to repair its audio files.",
                    definition.title
                ));
                return;
            }
            self.state
                .sounds
                .entry(sound_id.to_owned())
                .or_default()
                .is_enabled = true;
        } else {
            let _ = self.audio.set_sound_enabled(sound_id, false);
            self.state
                .sounds
                .entry(sound_id.to_owned())
                .or_default()
                .is_enabled = false;
        }

        let is_active = self.has_active_sounds();
        if !is_active && self.is_playing {
            self.audio.pause();
            self.is_playing = false;
        } else if !was_active && is_active && !self.is_playing {
            self.start_playback();
        }
        self.save();
    }

    pub fn toggle_playback(&mut self) {
        if !self.has_active_sounds() {
            return;
        }
        if self.is_playing {
            self.pause();
        } else {
            self.start_playback();
        }
    }

    pub fn play(&mut self) {
        if self.has_active_sounds() && !self.is_playing {
            self.start_playback();
        }
    }

    pub fn pause(&mut self) {
        if !self.is_playing {
            return;
        }
        self.audio.pause();
        self.is_playing = false;
        self.error = None;
    }

    pub fn set_theme(&mut self, theme: Theme) {
        if self.state.theme == theme {
            return;
        }
        self.state.theme = theme;
        self.save();
    }

    pub fn set_backdrop(&mut self, backdrop: Backdrop) {
        if self.state.backdrop == backdrop {
            return;
        }
        self.state.backdrop = backdrop;
        self.save();
    }

    pub fn on_audio_event(&mut self, event: AudioEvent) {
        match event {
            AudioEvent::Stopped(error) => {
                self.is_playing = false;
                if error.is_some() {
                    self.error =
                        Some("Playback stopped. Check your audio output and try again.".to_owned());
                }
            }
        }
    }

    pub fn save(&mut self) {
        match self.store.save(&self.state) {
            Ok(()) => self.save_error = None,
            Err(error) => {
                self.save_error = Some(format!("Could not save settings: {error}"));
            }
        }
    }

    fn initialize(&mut self) {
        self.audio.set_master_volume(self.state.master_volume);

        for definition in self.definitions {
            let saved = self
                .state
                .sounds
                .get(definition.id)
                .copied()
                .unwrap_or_default()
                .normalized();
            self.state.sounds.insert(definition.id.to_owned(), saved);
            self.audio.set_sound_volume(definition.id, saved.volume);
        }

        let saved_enabled: Vec<(&'static str, &'static str)> = self
            .definitions
            .iter()
            .filter(|definition| {
                self.state
                    .sounds
                    .get(definition.id)
                    .is_some_and(|sound| sound.is_enabled)
            })
            .map(|definition| (definition.id, definition.title))
            .collect();

        let mut any_enabled = false;
        for (id, title) in saved_enabled {
            match self.audio.set_sound_enabled(id, true) {
                Ok(()) => any_enabled = true,
                Err(_) => {
                    if let Some(sound) = self.state.sounds.get_mut(id) {
                        sound.is_enabled = false;
                    }
                    self.error = Some(format!(
                        "'{title}' could not be loaded. Reinstall the app to repair its audio files."
                    ));
                }
            }
        }
        if any_enabled {
            self.start_playback();
        }
    }

    fn start_playback(&mut self) {
        match self.audio.play() {
            Ok(()) => {
                self.is_playing = true;
                self.error = None;
            }
            Err(_) => {
                self.is_playing = false;
                self.error = Some(
                    "Playback could not start. Check your audio output and try again.".to_owned(),
                );
            }
        }
    }

    fn has_active_sounds(&self) -> bool {
        self.state.sounds.values().any(|sound| sound.is_enabled)
    }

    fn definition(&self, sound_id: &str) -> Option<SoundDefinition> {
        self.definitions
            .iter()
            .find(|definition| definition.id == sound_id)
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::AudioError;
    use crate::builtin::BUILT_IN_SOUNDS;
    use crate::models::SoundState;
    use crate::state::JsonStateStore;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct FakeAudio {
        handler: Mutex<Option<crate::audio::AudioEventHandler>>,
        plays: AtomicUsize,
        pauses: AtomicUsize,
        fail_enable: AtomicUsize,
        fail_play: AtomicUsize,
    }

    impl FakeAudio {
        fn new() -> Self {
            Self {
                handler: Mutex::new(None),
                plays: AtomicUsize::new(0),
                pauses: AtomicUsize::new(0),
                fail_enable: AtomicUsize::new(0),
                fail_play: AtomicUsize::new(0),
            }
        }
        fn plays(&self) -> usize {
            self.plays.load(Ordering::SeqCst)
        }
        fn pauses(&self) -> usize {
            self.pauses.load(Ordering::SeqCst)
        }
    }

    impl AudioService for FakeAudio {
        fn set_event_handler(&self, handler: Option<crate::audio::AudioEventHandler>) {
            *self.handler.lock().unwrap() = handler;
        }
        fn set_master_volume(&self, _: f32) {}
        fn set_sound_volume(&self, _: &str, _: f32) {}
        fn set_sound_enabled(&self, _: &str, enabled: bool) -> Result<(), AudioError> {
            if enabled && self.fail_enable.load(Ordering::SeqCst) > 0 {
                return Err(AudioError::Source("missing file".into()));
            }
            Ok(())
        }
        fn play(&self) -> Result<(), AudioError> {
            if self.fail_play.load(Ordering::SeqCst) > 0 {
                return Err(AudioError::Device("no device".into()));
            }
            self.plays.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        fn pause(&self) {
            self.pauses.fetch_add(1, Ordering::SeqCst);
        }
    }

    struct MemoryStore {
        state: Mutex<AppState>,
    }

    struct FailingStore;

    impl StateStore for FailingStore {
        fn load(&self) -> AppState {
            AppState::default()
        }
        fn save(&self, _: &AppState) -> std::io::Result<()> {
            Err(std::io::Error::other("disk full"))
        }
    }

    impl MemoryStore {
        fn new() -> Self {
            Self {
                state: Mutex::new(AppState::default()),
            }
        }
    }

    impl StateStore for MemoryStore {
        fn load(&self) -> AppState {
            self.state.lock().unwrap().clone()
        }
        fn save(&self, state: &AppState) -> std::io::Result<()> {
            *self.state.lock().unwrap() = state.clone();
            Ok(())
        }
    }

    fn controller(audio: Arc<FakeAudio>) -> AppController {
        AppController::new(BUILT_IN_SOUNDS, audio, Box::new(MemoryStore::new()))
    }

    #[test]
    fn enabling_first_sound_starts_playback() {
        let audio = Arc::new(FakeAudio::new());
        let mut app = controller(audio.clone());
        app.set_sound_enabled("birds", true);
        assert_eq!(audio.plays(), 1);
        assert!(app.snapshot().is_playing);
        assert!(app.snapshot().has_active_sounds);
    }

    #[test]
    fn disabling_last_sound_stops_playback() {
        let audio = Arc::new(FakeAudio::new());
        let mut app = controller(audio.clone());
        app.set_sound_enabled("birds", true);
        app.set_sound_enabled("birds", false);
        assert_eq!(audio.pauses(), 1);
        assert!(!app.snapshot().is_playing);
        assert!(!app.snapshot().has_active_sounds);
    }

    #[test]
    fn playback_stopped_resets_state_and_reports_error() {
        let audio = Arc::new(FakeAudio::new());
        let mut app = controller(audio.clone());
        app.set_sound_enabled("birds", true);
        app.on_audio_event(AudioEvent::Stopped(Some("device removed".into())));
        assert!(!app.snapshot().is_playing);
        assert!(app.snapshot().has_error());
    }

    #[test]
    fn failure_to_enable_sound_keeps_it_disabled_and_reports_error() {
        let audio = Arc::new(FakeAudio::new());
        audio.fail_enable.store(1, Ordering::SeqCst);
        let mut app = controller(audio);
        app.set_sound_enabled("birds", true);
        let snapshot = app.snapshot();
        assert!(!snapshot.sounds[0].is_enabled);
        assert!(snapshot.error.unwrap().contains("Birds"));
    }

    #[test]
    fn failure_to_start_playback_reports_error() {
        let audio = Arc::new(FakeAudio::new());
        audio.fail_play.store(1, Ordering::SeqCst);
        let mut app = controller(audio);
        app.set_sound_enabled("birds", true);
        assert!(!app.snapshot().is_playing);
        assert!(app.snapshot().has_error());
        // The sound stays enabled so the user can retry with Play.
        assert!(app.snapshot().sounds[0].is_enabled);
    }

    #[test]
    fn saved_enabled_state_autoplays_on_start() {
        let audio = Arc::new(FakeAudio::new());
        let store = MemoryStore::new();
        {
            let mut state = store.state.lock().unwrap();
            state.sounds.insert(
                "rain".into(),
                SoundState {
                    is_enabled: true,
                    volume: 0.65,
                },
            );
        }
        let app = AppController::new(BUILT_IN_SOUNDS, audio.clone(), Box::new(store));
        assert_eq!(audio.plays(), 1);
        let snapshot = app.snapshot();
        assert!(snapshot.is_playing);
        assert!(
            snapshot
                .sounds
                .iter()
                .any(|sound| sound.id == "rain" && sound.is_enabled)
        );
        assert!(
            snapshot
                .sounds
                .iter()
                .all(|sound| sound.id != "rain" || (sound.volume - 0.65).abs() < 1e-6)
        );
    }

    #[test]
    fn unknown_saved_sound_is_ignored() {
        let audio = Arc::new(FakeAudio::new());
        let store = MemoryStore::new();
        store.state.lock().unwrap().sounds.insert(
            "removed".into(),
            SoundState {
                is_enabled: true,
                volume: 0.5,
            },
        );
        let app = AppController::new(BUILT_IN_SOUNDS, audio.clone(), Box::new(store));
        let snapshot = app.snapshot();
        assert!(!snapshot.is_playing);
        assert!(!snapshot.has_active_sounds);
        assert_eq!(audio.plays(), 0);
    }

    #[test]
    fn failed_save_is_reported() {
        let mut app = AppController::new(
            BUILT_IN_SOUNDS,
            Arc::new(FakeAudio::new()),
            Box::new(FailingStore),
        );
        app.set_master_volume(0.42);
        let snapshot = app.snapshot();
        assert!(snapshot.error.unwrap().contains("disk full"));
    }

    #[test]
    fn volume_changes_save_immediately() {
        let dir = std::env::temp_dir().join(format!(
            "blanket-core-volume-save-test-{}",
            std::process::id()
        ));
        let path = dir.join("state.json");
        let _ = std::fs::remove_dir_all(&dir);
        {
            let mut app = AppController::new(
                BUILT_IN_SOUNDS,
                Arc::new(FakeAudio::new()),
                Box::new(JsonStateStore::new(&path)),
            );
            app.set_master_volume(0.42);
            app.set_sound_volume("rain", 0.65);
            let loaded = JsonStateStore::new(&path).load();
            assert!((loaded.master_volume - 0.42).abs() < 1e-6);
            assert!((loaded.sounds["rain"].volume - 0.65).abs() < 1e-6);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn volumes_and_theme_persist() {
        let dir = std::env::temp_dir().join(format!("blanket-core-test-{}", std::process::id()));
        let path = dir.join("state.json");
        let _ = std::fs::remove_dir_all(&dir);
        let audio = Arc::new(FakeAudio::new());
        {
            let store = JsonStateStore::new(&path);
            let mut app = AppController::new(BUILT_IN_SOUNDS, audio.clone(), Box::new(store));
            app.set_master_volume(0.42);
            app.set_sound_volume("rain", 0.65);
            app.set_sound_enabled("rain", true);
            app.set_theme(Theme::Dark);
        }
        let store = JsonStateStore::new(&path);
        let loaded = store.load();
        assert!((loaded.master_volume - 0.42).abs() < 1e-6);
        assert_eq!(loaded.theme, Theme::Dark);
        assert!(loaded.sounds["rain"].is_enabled);
        assert!((loaded.sounds["rain"].volume - 0.65).abs() < 1e-6);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn backdrop_persists() {
        let dir =
            std::env::temp_dir().join(format!("blanket-core-backdrop-test-{}", std::process::id()));
        let path = dir.join("state.json");
        let _ = std::fs::remove_dir_all(&dir);
        let audio = Arc::new(FakeAudio::new());
        {
            let store = JsonStateStore::new(&path);
            let mut app = AppController::new(BUILT_IN_SOUNDS, audio.clone(), Box::new(store));
            assert_eq!(app.snapshot().backdrop, Backdrop::Mica);
            app.set_backdrop(Backdrop::Solid);
        }
        let loaded = JsonStateStore::new(&path).load();
        assert_eq!(loaded.backdrop, Backdrop::Solid);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
