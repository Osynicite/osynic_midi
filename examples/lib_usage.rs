//! Inspect a bundled configuration and the mapper's pure key-state decisions.
//!
//! This example does not open a MIDI device or inject keyboard input.

use osynic_midi::{ActiveKeys, Config, KeyEvent, MappingMode};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::load("configs/midi_config.json")?;
    let mode = MappingMode::Notes;

    println!("velocity threshold: {}", config.velocity_threshold);
    println!("mode: {mode:?}");
    println!("note 60 maps to: {:?}", config.get_key_for_note(60, &mode));

    // ActiveKeys turns accepted notes into key actions without touching Enigo.
    let mut held_keys = ActiveKeys::new();
    let events = [
        KeyEvent::NoteOn(60, 100),
        KeyEvent::NoteOn(60, 120), // repeated Note On is ignored
        KeyEvent::NoteOff(60),
    ];
    for event in events {
        let action = held_keys.handle_event(&config, &mode, event);
        println!("{event:?} -> {action:?}");
    }

    println!("note 36 maps to: {:?}", config.get_key_for_note(36, &mode));
    Ok(())
}
