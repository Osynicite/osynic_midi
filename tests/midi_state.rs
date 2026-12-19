use enigo::Key;
use osynic_midi::{ActiveKeys, Config, KeyAction, KeyEvent, MappingMode, parse_midi_message};
use std::collections::{HashMap, HashSet};

fn config(entries: &[(u8, &str)], velocity_threshold: u8) -> Config {
    Config {
        mapping_mode: Some(MappingMode::Notes),
        octaves: HashMap::new(),
        velocity_threshold,
        note_mappings: entries
            .iter()
            .map(|(note, key)| (*note, (*key).to_string()))
            .collect(),
    }
}

#[test]
fn parses_note_messages_on_all_sixteen_channels() {
    assert_eq!(
        parse_midi_message(&[0x90, 60, 100]),
        Some(KeyEvent::NoteOn(60, 100))
    );
    assert_eq!(
        parse_midi_message(&[0x9F, 60, 1]),
        Some(KeyEvent::NoteOn(60, 1))
    );
    assert_eq!(
        parse_midi_message(&[0x81, 60, 64]),
        Some(KeyEvent::NoteOff(60))
    );
    assert_eq!(
        parse_midi_message(&[0x8F, 60, 0]),
        Some(KeyEvent::NoteOff(60))
    );
    assert_eq!(
        parse_midi_message(&[0x91, 60, 100]),
        Some(KeyEvent::NoteOn(60, 100))
    );
    assert_eq!(
        parse_midi_message(&[0x9F, 60, 0]),
        Some(KeyEvent::NoteOff(60))
    );
}

#[test]
fn ignores_non_note_malformed_and_out_of_range_messages() {
    let cases: &[&[u8]] = &[
        &[],
        &[0x90],
        &[0x90, 60],
        &[0x90, 60, 100, 0],
        &[0xB0, 7, 100],
        &[0xC0, 1],
        &[0xF8],
        &[0x90, 128, 100],
        &[0x90, 60, 128],
    ];

    for message in cases {
        assert_eq!(parse_midi_message(message), None, "message: {message:?}");
    }
}

#[test]
fn suppressed_note_off_does_not_release_a_key() {
    let config = config(&[(60, "A")], 64);
    let mode = MappingMode::Notes;
    let mut keys = ActiveKeys::new();

    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(60, 63)),
        None
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOff(60)),
        None
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(60, 64)),
        Some(KeyAction::Press(Key::Unicode('A')))
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOff(60)),
        Some(KeyAction::Release(Key::Unicode('A')))
    );
}

#[test]
fn repeated_note_on_presses_only_once() {
    let config = config(&[(60, "A")], 0);
    let mode = MappingMode::Notes;
    let mut keys = ActiveKeys::new();

    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(60, 100)),
        Some(KeyAction::Press(Key::Unicode('A')))
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(60, 120)),
        None
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOff(60)),
        Some(KeyAction::Release(Key::Unicode('A')))
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOff(60)),
        None
    );
}

#[test]
fn shared_key_is_released_only_after_the_last_note_ends() {
    let config = config(&[(60, "A"), (64, "A")], 0);
    let mode = MappingMode::Notes;
    let mut keys = ActiveKeys::new();

    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(60, 100)),
        Some(KeyAction::Press(Key::Unicode('A')))
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(64, 100)),
        None
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOff(60)),
        None
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOff(64)),
        Some(KeyAction::Release(Key::Unicode('A')))
    );
}

#[test]
fn release_all_emits_each_held_key_once_and_clears_state() {
    let config = config(&[(60, "A"), (62, "B"), (64, "A")], 0);
    let mode = MappingMode::Notes;
    let mut keys = ActiveKeys::new();

    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(60, 100)),
        Some(KeyAction::Press(Key::Unicode('A')))
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(62, 100)),
        Some(KeyAction::Press(Key::Unicode('B')))
    );
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOn(64, 100)),
        None
    );

    let released: HashSet<KeyAction> = keys.release_all(&config, &mode).into_iter().collect();
    let expected: HashSet<KeyAction> = [
        KeyAction::Release(Key::Unicode('A')),
        KeyAction::Release(Key::Unicode('B')),
    ]
    .into_iter()
    .collect();
    assert_eq!(released, expected);
    assert!(keys.release_all(&config, &mode).is_empty());
    assert_eq!(
        keys.handle_event(&config, &mode, KeyEvent::NoteOff(60)),
        None
    );
}
