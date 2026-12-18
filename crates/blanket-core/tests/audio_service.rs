use blanket_core::audio::{AudioService, FileSoundSource, WasapiAudioService};
use blanket_core::models::SoundDefinition;
use std::sync::Arc;

const MISSING: SoundDefinition = SoundDefinition {
    id: "missing",
    title: "Missing",
    file_name: "missing.ogg",
};

#[test]
fn enabling_sound_with_missing_file_returns_error() {
    let directory =
        std::env::temp_dir().join(format!("blanket-tests-audio-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let service =
        WasapiAudioService::new([MISSING], Arc::new(FileSoundSource::new(directory.clone())))
            .unwrap();
    let result = service.set_sound_enabled("missing", true);
    assert!(result.is_err());
    let _ = std::fs::remove_dir_all(&directory);
}
