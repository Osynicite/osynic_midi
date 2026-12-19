use enigo::{Enigo, Settings};
use midir::MidiInput;
use std::error::Error;
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::mpsc;

use crate::core::{Config, KeyEvent, KeyboardMapper, MappingMode, parse_midi_message};

/// Start MIDI to keyboard mapping
pub async fn start_mapping(
    config_path: String,
    device_name: String,
    mode: MappingMode,
) -> Result<(), Box<dyn Error>> {
    // Load configuration
    println!("\nLoading configuration from: {}", config_path);
    let config = Config::load(&config_path)?;

    println!("Using mapping mode: {:?}", mode);

    // Initialize Enigo
    let enigo = Arc::new(Mutex::new(Enigo::new(&Settings::default())?));
    let mapper = Arc::new(KeyboardMapper::new(config, Arc::clone(&enigo), mode));

    // Use an unbounded queue so a busy key handler cannot drop a Note Off and
    // leave a held key behind. The callback only enqueues and never blocks.
    let (tx, mut rx) = mpsc::unbounded_channel::<KeyEvent>();

    // Connect to MIDI device by name (not index, to avoid port list ordering issues)
    let midi_in = MidiInput::new("osynic-midi")?;
    let in_ports = midi_in.ports();
    let in_port = in_ports
        .iter()
        .find(|p| midi_in.port_name(p).unwrap_or_default() == device_name)
        .ok_or(format!("MIDI device '{}' not found", device_name))?;

    println!("Opening MIDI connection: {}", device_name);

    let tx_clone = tx.clone();
    let _conn_in = midi_in.connect(
        in_port,
        "osynic-midi",
        move |_stamp, message, _| {
            if let Some(event) = parse_midi_message(message) {
                let _ = tx_clone.send(event);
            }
        },
        (),
    )?;

    // Create event handler task
    let event_handler = tokio::spawn({
        let mapper = Arc::clone(&mapper);
        async move {
            while let Some(event) = rx.recv().await {
                if let Err(e) = mapper.handle_event(event) {
                    eprintln!("Error handling event: {}", e);
                }
            }
        }
    });

    println!("\n✓ MIDI mapping is active!");
    println!("Press Ctrl+C to stop, or use the keyboard/MIDI device to interact.\n");

    // Stop on Ctrl+C and release keys before the process exits.
    let _ = tokio::signal::ctrl_c().await;

    println!("Shutting down...");
    if let Err(error) = mapper.release_all() {
        eprintln!("Failed to release held keys during shutdown: {error}");
    }
    drop(tx);
    event_handler.abort();

    Ok(())
}
