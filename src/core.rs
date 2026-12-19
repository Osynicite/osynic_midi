use enigo::{
    Direction::{Press, Release},
    Enigo, Key, Keyboard,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::sync::{Arc, Mutex};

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
        let config_str = std::fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&config_str)?;
        Ok(config)
    }

    pub fn note_to_pitch(note: u8) -> (u8, String) {
        let octave = note / 12 - 1;
        let pitch = match note % 12 {
            0 => "C",
            1 => "C#/Db",
            2 => "D",
            3 => "D#/Eb",
            4 => "E",
            5 => "F",
            6 => "F#/Gb",
            7 => "G",
            8 => "G#/Ab",
            9 => "A",
            10 => "A#/Bb",
            11 => "B",
            _ => unreachable!(),
        };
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

        key_str.and_then(|key_str| match key_str.as_str() {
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
            "A" => Some(Key::Unicode('A')),
            "B" => Some(Key::Unicode('B')),
            "C" => Some(Key::Unicode('C')),
            "D" => Some(Key::Unicode('D')),
            "E" => Some(Key::Unicode('E')),
            "F" => Some(Key::Unicode('F')),
            "G" => Some(Key::Unicode('G')),
            "H" => Some(Key::Unicode('H')),
            "I" => Some(Key::Unicode('I')),
            "J" => Some(Key::Unicode('J')),
            "K" => Some(Key::Unicode('K')),
            "L" => Some(Key::Unicode('L')),
            "M" => Some(Key::Unicode('M')),
            "N" => Some(Key::Unicode('N')),
            "O" => Some(Key::Unicode('O')),
            "P" => Some(Key::Unicode('P')),
            "Q" => Some(Key::Unicode('Q')),
            "R" => Some(Key::Unicode('R')),
            "S" => Some(Key::Unicode('S')),
            "T" => Some(Key::Unicode('T')),
            "U" => Some(Key::Unicode('U')),
            "V" => Some(Key::Unicode('V')),
            "W" => Some(Key::Unicode('W')),
            "X" => Some(Key::Unicode('X')),
            "Y" => Some(Key::Unicode('Y')),
            "Z" => Some(Key::Unicode('Z')),
            "RAlt" => Some(Key::Alt),
            _ => None,
        })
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
