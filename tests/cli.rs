use std::path::PathBuf;
use std::process::{Command, Stdio};

fn binary() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_osynic-midi"));
    command
        .current_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")))
        .stdin(Stdio::null());
    command
}

#[test]
fn help_lists_the_public_commands() {
    let output = binary().arg("--help").output().expect("run --help");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    for command in [
        "list-devices",
        "list-configs",
        "start",
        "create",
        "load-local",
    ] {
        assert!(stdout.contains(command), "missing {command} in: {stdout}");
    }
}

#[test]
fn list_configs_succeeds_without_midi_hardware() {
    let output = binary()
        .arg("list-configs")
        .output()
        .expect("run list-configs");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("midi_config.json"), "{stdout}");
    assert!(stdout.contains("midi_config_8kar.json"), "{stdout}");
}

#[test]
fn invalid_start_mode_fails_before_any_prompt() {
    let output = binary()
        .args([
            "start",
            "--config",
            "configs/midi_config.json",
            "--mode",
            "bogus",
        ])
        .output()
        .expect("run start with an invalid mode");
    assert!(!output.status.success(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr).to_lowercase();
    let stdout = String::from_utf8_lossy(&output.stdout).to_lowercase();
    assert!(stderr.contains("invalid mapping mode"), "{stderr}");
    assert!(!stdout.contains("select mapping mode"), "{stdout}");
}

#[test]
fn top_level_flags_are_honored() {
    let output = binary()
        .args(["--config", "configs/midi_config.json", "--mode", "bogus"])
        .output()
        .expect("run top-level config and mode flags");
    assert!(!output.status.success(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr).to_lowercase();
    assert!(stderr.contains("invalid mapping mode"), "{stderr}");
}

#[test]
fn missing_config_is_reported_instead_of_prompting_for_mode() {
    let output = binary()
        .args([
            "start",
            "--config",
            "configs/this-file-does-not-exist.json",
            "--mode",
            "notes",
        ])
        .output()
        .expect("run start with a missing config");
    assert!(!output.status.success(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("this-file-does-not-exist.json"), "{stderr}");
    assert!(!stderr.contains("Select mapping mode"), "{stderr}");
}
