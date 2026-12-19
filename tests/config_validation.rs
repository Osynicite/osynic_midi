use enigo::Key;
use osynic_midi::{Config, MappingMode, key_from_label};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);

fn valid_config() -> Config {
    Config {
        mapping_mode: Some(MappingMode::Notes),
        octaves: HashMap::from([(
            "-1".to_string(),
            HashMap::from([("C".to_string(), "A".to_string())]),
        )]),
        velocity_threshold: 64,
        note_mappings: HashMap::from([(60, "Space".to_string())]),
    }
}

fn load_invalid(contents: &str) -> String {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "osynic-midi-invalid-{}.json",
        FIXTURE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&path, contents).expect("write synthetic invalid config");
    let result = Config::load(path.to_str().expect("temporary path is UTF-8"));
    let _ = fs::remove_file(&path);
    result
        .expect_err("invalid config must be rejected")
        .to_string()
}

#[test]
fn loads_every_shipped_configuration() {
    let config_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("configs");
    let mut count = 0;

    for entry in fs::read_dir(&config_dir).expect("configs directory must exist") {
        let path = entry.expect("read config directory entry").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
            continue;
        }
        Config::load(path.to_str().expect("config path is UTF-8"))
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        count += 1;
    }

    assert_eq!(count, 14, "all shipped configs should be checked");
}

#[test]
fn valid_configuration_passes_validation() {
    let mut config = valid_config();
    config.validate().expect("valid notes config");

    config.mapping_mode = None;
    config.validate().expect("mapping_mode remains optional");

    config.mapping_mode = Some(MappingMode::Octaves);
    config.validate().expect("valid octaves config");
}

#[test]
fn rejects_invalid_threshold_and_note_range() {
    let mut config = valid_config();
    config.velocity_threshold = 128;
    assert!(
        config
            .validate()
            .unwrap_err()
            .contains("velocity_threshold")
    );
    assert!(
        load_invalid(r#"{"octaves":{},"velocity_threshold":128,"note_mappings":{}}"#)
            .contains("velocity_threshold")
    );

    let mut config = valid_config();
    config.note_mappings.insert(128, "A".to_string());
    assert!(config.validate().unwrap_err().contains("note_mappings"));
    let message =
        load_invalid(r#"{"octaves":{},"velocity_threshold":0,"note_mappings":{"128":"A"}}"#);
    assert!(
        message.contains("note_mappings") && message.contains("128"),
        "{message}"
    );
}

#[test]
fn rejects_unknown_or_wrong_case_key_labels() {
    let mut config = valid_config();
    config.note_mappings.insert(60, "v".to_string());
    assert!(config.validate().unwrap_err().contains("unsupported key"));

    config.note_mappings.insert(60, "Key_60".to_string());
    assert!(config.validate().unwrap_err().contains("unsupported key"));

    config.note_mappings.insert(60, "Space".to_string());
    config.validate().expect("named keys are valid");
}

#[test]
fn rejects_invalid_octave_names_pitches_and_keys() {
    let mut config = valid_config();
    config.octaves = HashMap::from([(
        "10".to_string(),
        HashMap::from([("C".to_string(), "A".to_string())]),
    )]);
    assert!(config.validate().unwrap_err().contains("octave"));

    let mut config = valid_config();
    config.octaves = HashMap::from([(
        "4".to_string(),
        HashMap::from([("H".to_string(), "A".to_string())]),
    )]);
    assert!(config.validate().unwrap_err().contains("pitch"));

    let mut config = valid_config();
    config.octaves = HashMap::from([(
        "-1".to_string(),
        HashMap::from([("C".to_string(), "Key_0".to_string())]),
    )]);
    assert!(config.validate().unwrap_err().contains("unsupported key"));
}

#[test]
fn note_to_pitch_uses_standard_midi_octaves_without_underflow() {
    assert_eq!(Config::note_to_pitch(0), (-1, "C".to_string()));
    assert_eq!(Config::note_to_pitch(11), (-1, "B".to_string()));
    assert_eq!(Config::note_to_pitch(12), (0, "C".to_string()));
    assert_eq!(Config::note_to_pitch(60), (4, "C".to_string()));
    assert_eq!(Config::note_to_pitch(127), (9, "G".to_string()));
}

#[test]
fn octave_mode_can_map_the_lowest_midi_note() {
    let mut config = valid_config();
    config.mapping_mode = Some(MappingMode::Octaves);
    config.validate().expect("octave -1 is valid");

    assert_eq!(
        config.get_key_for_note(0, &MappingMode::Octaves),
        Some(Key::Unicode('A'))
    );
}

#[test]
fn key_label_parser_matches_the_documented_supported_set() {
    for letter in 'A'..='Z' {
        assert_eq!(
            key_from_label(&letter.to_string()),
            Some(Key::Unicode(letter))
        );
    }
    for symbol in [',', '.', '/', ';', '\'', '[', ']', '\\', '-', '='] {
        assert_eq!(
            key_from_label(&symbol.to_string()),
            Some(Key::Unicode(symbol))
        );
    }
    assert_eq!(key_from_label("Space"), Some(Key::Space));
    assert_eq!(key_from_label("Left"), Some(Key::LeftArrow));
    assert_eq!(key_from_label("Right"), Some(Key::RightArrow));
    assert_eq!(key_from_label("RAlt"), Some(Key::Alt));

    for invalid in ["", "a", "Key_A", "AB", "Enter", "é", " V"] {
        assert_eq!(key_from_label(invalid), None, "label: {invalid:?}");
    }
}
