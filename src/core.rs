use enigo::{
    Direction::{Press, Release},
    Enigo, Key, Keyboard,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::sync::{Arc, Mutex};

/// Canonical pitch names used by octave-mode configurations.
pub const PITCH_NAMES: [&str; 12] = [
    "C", "C#/Db", "D", "D#/Eb", "E", "F", "F#/Gb", "G", "G#/Ab", "A", "A#/Bb", "B",
];

/// Lowest octave reachable by MIDI notes 0–11.
pub const MIN_OCTAVE: i8 = -1;

/// Highest octave reachable by MIDI note 127.
pub const MAX_OCTAVE: i8 = 9;

/// Parse a documented keyboard key label into the key sent through Enigo.
///
/// Labels are case-sensitive: `A`–`Z`, the punctuation listed in the README,
/// `Space`, `Left`, `Right`, and `RAlt`.
pub fn key_from_label(label: &str) -> Option<Key> {
    match label {
        "," => Some(Key::Unicode(',')),
        "." => Some(Key::Unicode('.')),
        "/" => Some(Key::Unicode('/')),
        ";" => Some(Key::Unicode(';')),
        "'" => Some(Key::Unicode('\'')),
        "[" => Some(Key::Unicode('[')),
        "]" => Some(Key::Unicode(']')),
        "\\" => Some(Key::Unicode('\\')),
        "-" => Some(Key::Unicode('-')),
        "=" => Some(Key::Unicode('=')),
        "Space" => Some(Key::Space),
        "Left" => Some(Key::LeftArrow),
        "Right" => Some(Key::RightArrow),
        "RAlt" => Some(Key::Alt),
        _ => {
            let mut chars = label.chars();
            match (chars.next(), chars.next()) {
                (Some(letter), None) if letter.is_ascii_uppercase() => Some(Key::Unicode(letter)),
                _ => None,
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MappingMode {
    Octaves,
    Notes,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub mapping_mode: Option<MappingMode>,
    pub octaves: HashMap<String, HashMap<String, String>>,
    pub velocity_threshold: u8,
    pub note_mappings: HashMap<u8, String>,
}

impl Config {
    pub fn load(path: &str) -> Result<Self, Box<dyn Error>> {
        let config_str = std::fs::read_to_string(path)
            .map_err(|error| format!("failed to read configuration '{path}': {error}"))?;
        let config: Config = serde_json::from_str(&config_str)
            .map_err(|error| format!("failed to parse configuration '{path}': {error}"))?;
        config
            .validate()
            .map_err(|message| format!("invalid configuration in '{path}': {message}"))?;
        Ok(config)
    }

    /// Check ranges, octave/pitch names, and key labels without mutating the config.
    ///
    /// Both mapping tables are checked even when `mapping_mode` selects only one
    /// of them, so invalid data cannot stay hidden until the user switches modes.
    pub fn validate(&self) -> Result<(), String> {
        if self.velocity_threshold > 127 {
            return Err(format!(
                "velocity_threshold {} is outside 0..=127",
                self.velocity_threshold
            ));
        }

        let mut note_mappings: Vec<_> = self.note_mappings.iter().collect();
        note_mappings.sort_by_key(|(note, _)| **note);
        for (note, key) in note_mappings {
            if *note > 127 {
                return Err(format!("note_mappings key {note} is outside 0..=127"));
            }
            if key_from_label(key).is_none() {
                return Err(format!(
                    "note_mappings[{note}] uses unsupported key {key:?}"
                ));
            }
        }

        let mut octaves: Vec<_> = self.octaves.iter().collect();
        octaves.sort_by_key(|(left, _)| *left);
        for (octave, pitches) in octaves {
            let parsed_octave = octave.parse::<i8>().ok();
            if !parsed_octave.is_some_and(|value| (MIN_OCTAVE..=MAX_OCTAVE).contains(&value))
                || parsed_octave.map(|value| value.to_string()).as_deref() != Some(octave.as_str())
            {
                return Err(format!(
                    "octaves[{octave:?}] must be a canonical integer in {MIN_OCTAVE}..={MAX_OCTAVE}"
                ));
            }

            let mut pitches: Vec<_> = pitches.iter().collect();
            pitches.sort_by_key(|(left, _)| *left);
            for (pitch, key) in pitches {
                if !PITCH_NAMES.contains(&pitch.as_str()) {
                    return Err(format!(
                        "octaves[{octave:?}][{pitch:?}] is not a supported pitch name"
                    ));
                }
                if key_from_label(key).is_none() {
                    return Err(format!(
                        "octaves[{octave:?}][{pitch:?}] uses unsupported key {key:?}"
                    ));
                }
            }
        }

        Ok(())
    }

    /// Convert a MIDI note (0–127) to its standard octave and pitch name.
    ///
    /// Notes 0–11 belong to octave `-1`; note 60 is `C` in octave `4`.
    pub fn note_to_pitch(note: u8) -> (i8, String) {
        let octave = (i16::from(note) / 12 - 1) as i8;
        let pitch = PITCH_NAMES[usize::from(note % 12)];
        (octave, pitch.to_string())
    }

    pub fn get_key_for_note(&self, note: u8, mode: &MappingMode) -> Option<Key> {
        let key_str = match mode {
            MappingMode::Notes => self.note_mappings.get(&note).cloned(),
            MappingMode::Octaves => {
                let (octave, pitch) = Self::note_to_pitch(note);
                self.octaves
                    .get(&octave.to_string())
                    .and_then(|octave_map| octave_map.get(&pitch).cloned())
            }
        };

        key_str.and_then(|key_str| key_from_label(&key_str))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    NoteOn(u8, u8), // (note, velocity)
    NoteOff(u8),    // note
}

/// Decode a three-byte MIDI channel voice message into a note event.
///
/// Note On/Off are recognized on all 16 channels. A Note On with velocity zero
/// is the running-status-independent equivalent of Note Off. Other message
/// types, wrong lengths, and data bytes above 127 are ignored.
pub fn parse_midi_message(message: &[u8]) -> Option<KeyEvent> {
    let [status, note, velocity] = message else {
        return None;
    };
    if *note > 127 || *velocity > 127 {
        return None;
    }

    match status & 0xF0 {
        0x90 if *velocity > 0 => Some(KeyEvent::NoteOn(*note, *velocity)),
        0x80 | 0x90 => Some(KeyEvent::NoteOff(*note)),
        _ => None,
    }
}

/// A keyboard action produced by the note state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyAction {
    Press(Key),
    Release(Key),
}

/// Tracks notes accepted by the mapper so that key presses and releases stay balanced.
#[derive(Debug, Default)]
pub struct ActiveKeys {
    notes: HashSet<u8>,
}

impl ActiveKeys {
    /// Create an empty note state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Update the active-note state and return the single key action to perform, if any.
    ///
    /// Notes below the velocity threshold are ignored completely, including their
    /// later Note Off. Repeated Note On messages are deduplicated, and a key is
    /// released only when no other active note uses it.
    pub fn handle_event(
        &mut self,
        config: &Config,
        mode: &MappingMode,
        event: KeyEvent,
    ) -> Option<KeyAction> {
        match event {
            KeyEvent::NoteOn(note, velocity) => {
                if velocity < config.velocity_threshold {
                    return None;
                }
                let key = config.get_key_for_note(note, mode)?;
                if !self.notes.insert(note) {
                    return None;
                }
                let still_held = self.notes.iter().any(|other| {
                    *other != note && config.get_key_for_note(*other, mode) == Some(key)
                });
                (!still_held).then_some(KeyAction::Press(key))
            }
            KeyEvent::NoteOff(note) => {
                if !self.notes.remove(&note) {
                    return None;
                }
                let key = config.get_key_for_note(note, mode)?;
                let still_held = self
                    .notes
                    .iter()
                    .any(|other| config.get_key_for_note(*other, mode) == Some(key));
                (!still_held).then_some(KeyAction::Release(key))
            }
        }
    }

    /// Forget all active notes and emit one Release for each distinct key still held.
    pub fn release_all(&mut self, config: &Config, mode: &MappingMode) -> Vec<KeyAction> {
        let mut released = HashSet::new();
        let mut actions = Vec::new();

        for note in self.notes.drain() {
            if let Some(key) = config.get_key_for_note(note, mode) {
                if released.insert(key) {
                    actions.push(KeyAction::Release(key));
                }
            }
        }

        actions
    }
}

pub struct KeyboardMapper {
    pub config: Config,
    pub enigo: Arc<Mutex<Enigo>>,
    pub mode: MappingMode,
    active_keys: Mutex<ActiveKeys>,
}

impl KeyboardMapper {
    pub fn new(config: Config, enigo: Arc<Mutex<Enigo>>, mode: MappingMode) -> Self {
        Self {
            config,
            enigo,
            mode,
            active_keys: Mutex::new(ActiveKeys::new()),
        }
    }

    pub fn handle_event(&self, event: KeyEvent) -> Result<(), Box<dyn Error>> {
        let mut active_keys = self
            .active_keys
            .lock()
            .map_err(|_| std::io::Error::other("active key state lock poisoned"))?;
        let Some(action) = active_keys.handle_event(&self.config, &self.mode, event) else {
            return Ok(());
        };

        let mut enigo_guard = self
            .enigo
            .lock()
            .map_err(|_| std::io::Error::other("keyboard output lock poisoned"))?;
        match action {
            KeyAction::Press(key) => enigo_guard.key(key, Press)?,
            KeyAction::Release(key) => enigo_guard.key(key, Release)?,
        }
        Ok(())
    }

    /// Release every key held by the mapper. Call this during orderly shutdown.
    pub fn release_all(&self) -> Result<(), Box<dyn Error>> {
        let actions = self
            .active_keys
            .lock()
            .map_err(|_| std::io::Error::other("active key state lock poisoned"))?
            .release_all(&self.config, &self.mode);

        if actions.is_empty() {
            return Ok(());
        }

        let mut enigo_guard = self
            .enigo
            .lock()
            .map_err(|_| std::io::Error::other("keyboard output lock poisoned"))?;
        for action in actions {
            let KeyAction::Release(key) = action else {
                continue;
            };
            enigo_guard.key(key, Release)?;
        }
        Ok(())
    }
}
