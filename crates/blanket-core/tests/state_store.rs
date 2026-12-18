#![cfg(test)]

use blanket_core::models::{AppState, Backdrop, SoundState, Theme};
use blanket_core::state::{JsonStateStore, StateStore};

fn temp_path(name: &str) -> std::path::PathBuf {
    let directory =
        std::env::temp_dir().join(format!("blanket-tests-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&directory);
    directory.join("state.json")
}

#[test]
fn save_and_load_round_trips_state() {
    let path = temp_path("roundtrip");
    let store = JsonStateStore::new(&path);
    let state = AppState {
        master_volume: 0.42,
        theme: Theme::Dark,
        backdrop: Backdrop::Solid,
        sounds: [(
            "rain".to_owned(),
            SoundState {
                is_enabled: true,
                volume: 0.65,
            },
        )]
        .into_iter()
        .collect(),
        ..AppState::default()
    };
    store.save(&state).unwrap();
    let loaded = JsonStateStore::new(&path).load();
    assert_eq!(loaded.schema_version, 1);
    assert!((loaded.master_volume - 0.42).abs() < 1e-6);
    assert_eq!(loaded.theme, Theme::Dark);
    assert_eq!(loaded.backdrop, Backdrop::Solid);
    assert!(loaded.sounds["rain"].is_enabled);
    assert!((loaded.sounds["rain"].volume - 0.65).abs() < 1e-6);
    let tmp_files: Vec<_> = std::fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "tmp"))
        .collect();
    assert!(tmp_files.is_empty());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn load_invalid_json_returns_defaults() {
    let path = temp_path("invalid");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "this is not json").unwrap();
    let loaded = JsonStateStore::new(&path).load();
    assert_eq!(loaded.schema_version, 1);
    assert!((loaded.master_volume - 0.7).abs() < 1e-6);
    assert!(loaded.sounds.is_empty());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn load_null_sounds_returns_defaults() {
    let path = temp_path("null-sounds");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"{"schemaVersion":1,"masterVolume":0.3,"theme":"System","sounds":null}"#,
    )
    .unwrap();
    let loaded = JsonStateStore::new(&path).load();
    assert!((loaded.master_volume - 0.7).abs() < 1e-6);
    assert!(loaded.sounds.is_empty());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn load_wrong_schema_version_returns_defaults() {
    let path = temp_path("schema");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"{"schemaVersion":2,"masterVolume":0.3,"theme":"System","sounds":{}}"#,
    )
    .unwrap();
    let loaded = JsonStateStore::new(&path).load();
    assert!((loaded.master_volume - 0.7).abs() < 1e-6);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn load_missing_backdrop_uses_mica_default() {
    let path = temp_path("old-backdrop");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"{"schemaVersion":1,"masterVolume":0.3,"theme":"Dark","sounds":{}}"#,
    )
    .unwrap();
    let loaded = JsonStateStore::new(&path).load();
    assert_eq!(loaded.backdrop, Backdrop::Mica);
    assert_eq!(loaded.theme, Theme::Dark);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn load_removed_mica_alt_falls_back_to_mica() {
    let path = temp_path("removed-mica-alt");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"{"schemaVersion":1,"masterVolume":0.3,"theme":"Dark","backdrop":"MicaAlt","sounds":{}}"#,
    )
    .unwrap();
    let loaded = JsonStateStore::new(&path).load();
    assert_eq!(loaded.backdrop, Backdrop::Mica);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
