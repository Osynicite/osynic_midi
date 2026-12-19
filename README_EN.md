# Osynic MIDI

[![CI](https://github.com/Osynicite/osynic_midi/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_midi/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_midi)](https://crates.io/crates/osynic_midi)
[![docs.rs](https://img.shields.io/docsrs/osynic_midi)](https://docs.rs/osynic_midi)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

English · [中文](README.md)

`osynic_midi` is a Rust library and command-line tool that maps incoming MIDI notes to keyboard keys; the binary is named `osynic-midi`.
It is intended for controlling other desktop programs from a MIDI keyboard. This is not an official osu! or other game project, and it does not provide MIDI output, a graphical interface, or a background service.

## Supported scope

| Capability | Rust library | CLI | Notes |
| --- | --- | --- | --- |
| Incoming MIDI note → keyboard key | Supported | Supported | Connects one MIDI input port by device name; the OS must allow simulated keyboard input |
| Notes mode | Supported | Supported | Maps MIDI notes 0–127 to key labels |
| Octaves mode | Supported | Supported | Uses standard octaves `-1..=9` and 12 canonical pitch names |
| Velocity threshold | Supported | Supported | Range 0–127; a Note On below the threshold and its later Note Off are both ignored |
| Configuration creation and local files | Interactive API | Supported | `create` writes under `configs/` in the current working directory; `load-local` reads any JSON path |
| Bundled configurations | Read | Read | Fourteen example configurations live under `configs/` and pass load validation |
| MIDI output, GUI, WebAssembly | Not supported | Not supported | Outside the current scope |

Tests and CI use synthetic MIDI messages and configurations; they do not connect a physical MIDI device or inject keys into the desktop.
CI compiles and runs tests on Ubuntu and Windows, and Linux builds need the ALSA development package. Physical devices, OS input injection,
and macOS runtime behavior have no automated end-to-end coverage, so “builds and tests pass” is not a claim of validation on every platform.

## Installation

The last version published to crates.io is `0.1.0`; the fixes on the default branch have not been released yet. To use the behavior described here, install from source:

```bash
git clone https://github.com/Osynicite/osynic_midi.git
cd osynic_midi
cargo install --path . --locked
```

Rust 1.85.0 or newer is required (edition 2024). On Ubuntu/Debian, install `libasound2-dev` and `pkg-config` before building
(`sudo apt-get install libasound2-dev pkg-config`). To use the default branch as a library (this does not pin a commit; pin an audited commit for reproducible builds):

```toml
[dependencies]
osynic_midi = { git = "https://github.com/Osynicite/osynic_midi", default-features = false }
```

## Rust quick start

The example below only reads a configuration and looks up a mapping. It does not connect a MIDI device or inject keys:

```rust,no_run
use osynic_midi::{Config, MappingMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load("configs/midi_config.json")?;
    let key = config.get_key_for_note(60, &MappingMode::Notes);
    println!(
        "threshold={}, C4={:?}",
        config.velocity_threshold, key
    );
    Ok(())
}
```

A runnable example is [examples/lib_usage.rs](examples/lib_usage.rs); start it with `cargo run --example lib_usage --locked`.
A real MIDI session is started through `start_mapping`; see [docs.rs](https://docs.rs/osynic_midi) for the parameters.

## CLI quick start

```bash
osynic-midi list-configs
osynic-midi list-devices
osynic-midi start
osynic-midi start --config configs/midi_config.json --mode notes
osynic-midi load-local --config /path/to/config.json --mode octaves
osynic-midi create
```

Running `osynic-midi` without arguments opens the interactive main menu. `start` without `-c/-m` asks for the configuration and mode;
providing `-c` and/or `-m` skips the matching prompt, but the MIDI device is always selected from an interactive list.
`-m` accepts only `notes` or `octaves` (case-insensitive); any other value reports an error and exits with a non-zero status.
`load-local` reads a JSON configuration from any path, and `create` writes a new mapping file under the current working directory.

## Usage conventions

- A configuration is JSON with `mapping_mode` (optional; `"notes"` or `"octaves"`), `octaves`, `velocity_threshold`, and `note_mappings`.
  See the [configuration reference](docs/configuration.md) for fields and a complete example (maintained in Chinese).
- Loading validates the velocity threshold, note keys `0–127`, octave keys `"-1"`–`"9"`, canonical pitch names, and key labels.
  Both mapping tables are checked even when only one mode is selected; an invalid configuration fails immediately.
- Supported key labels are case-sensitive: `A`–`Z`, `, . / ; ' [ ] \ - =`, `Space`, `Left`, `Right`, and `RAlt`.
  Lowercase letters and labels such as `Key_A` are not supported.
- Note On/Off messages are recognized by the high nibble of the status byte on all 16 channels. A Note On with velocity zero
  is treated as Note Off; other messages and malformed data are ignored.
- The mapper tracks active notes: a shared key is released only after the last note using it ends, and shutdown releases keys still held by the mapper.
- A session connects one input device, matched exactly by port name. Missing or invalid configurations, missing devices, and keyboard output failures return errors.

## Development

Run these commands from the repository root; CI uses the same checks:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked
cargo check --no-default-features --all-targets --locked
```

The MSRV job also runs `cargo +1.85.0 test --all-features --locked` and the no-default-features check. Tests require no hardware setup;
do not commit real MIDI data or recordings.

- Contributing: [CONTRIBUTING.md](CONTRIBUTING.md)
- Coding-agent guide: [AGENTS.md](AGENTS.md)
- Release process: [RELEASING.md](RELEASING.md)
- Changelog: [CHANGELOG.md](CHANGELOG.md)
- Rust API: [docs.rs/osynic_midi](https://docs.rs/osynic_midi)

## Credits and license

The project uses [midir](https://github.com/Boddlnagg/midir) for MIDI input and [enigo](https://github.com/enigo-rs/enigo) for simulated keyboard input,
along with [tokio](https://github.com/tokio-rs/tokio), [inquire](https://github.com/mikaelmello/inquire), and
[clap](https://github.com/clap-rs/clap). See [LICENSE](LICENSE); this project is released under the MIT License.
