use clap::{Parser, Subcommand};
use inquire::Select;
use osynic_midi::{
    Config,
    core::MappingMode,
    create_config_interactive,
    discovery::{display_configs, display_devices},
    interactive::{select_config, select_device, select_mode},
    select_local_config, start_mapping,
};

#[derive(Parser)]
#[command(name = "osynic-midi")]
#[command(about = "MIDI to Keyboard mapper for Osynic", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Configuration file path
    #[arg(short, long)]
    config: Option<String>,

    /// Mapping mode: octaves or notes
    #[arg(short, long)]
    mode: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// List available MIDI input devices
    ListDevices,
    /// List available configuration files
    ListConfigs,
    /// Start MIDI mapping with interactive setup
    Start {
        /// Configuration file path (will prompt if not provided)
        #[arg(short, long)]
        config: Option<String>,

        /// Mapping mode: octaves or notes (will prompt if not provided)
        #[arg(short, long)]
        mode: Option<String>,
    },
    /// Create a new MIDI mapping configuration file
    #[command(
        about = "Create a new MIDI mapping configuration file",
        long_about = "Interactively create a new MIDI mapping configuration file.\n\n\
                           You can choose between two modes:\n  \
                           • Notes Mode: Map individual MIDI note numbers to keyboard keys\n  \
                           • Octaves Mode: Map by octaves and pitch within each octave\n\n\
                           The config file will be saved to the configs/ directory."
    )]
    Create,
    /// Load a configuration file from a local path
    #[command(
        name = "load-local",
        about = "Load a configuration file from a local path",
        long_about = "Load a configuration file from anywhere on your file system.\n\n\
                           This allows you to use MIDI mapping configs stored outside the default configs/ directory.\n\n\
                           Usage:\n  \
                           • Interactive: osynic-midi load-local (will prompt for file path)\n  \
                           • With path: osynic-midi load-local -c /path/to/config.json\n  \
                           • With mode: osynic-midi load-local -c config.json -m notes"
    )]
    LoadLocal {
        /// Configuration file path
        #[arg(short, long)]
        config: Option<String>,

        /// Mapping mode: octaves or notes (will prompt if not provided)
        #[arg(short, long)]
        mode: Option<String>,
    },
}

/// Start the MIDI to keyboard mapping
#[tokio::main]
async fn main() {
    let Cli {
        command,
        config,
        mode,
    } = Cli::parse();

    let result = match command {
        Some(Commands::ListDevices) => display_devices(),
        Some(Commands::ListConfigs) => display_configs(),
        Some(Commands::Start { config, mode }) => start_cli_mapping(config, mode).await,
        Some(Commands::Create) => {
            match create_config_interactive().await {
                Ok(_config_filename) => {
                    // Config created successfully - just return Ok
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
        Some(Commands::LoadLocal { config, mode }) => load_local_mapping(config, mode).await,
        None if config.is_some() || mode.is_some() => start_cli_mapping(config, mode).await,
        None => {
            // Show main menu for configuration selection
            show_main_menu().await
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn parse_mode_arg(value: &str) -> Result<MappingMode, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "octaves" => Ok(MappingMode::Octaves),
        "notes" => Ok(MappingMode::Notes),
        _ => Err(format!(
            "invalid mapping mode '{value}'; expected 'notes' or 'octaves'"
        )),
    }
}

fn mode_from_sources(
    mode_arg: Option<&str>,
    configured_mode: Option<MappingMode>,
) -> Result<Option<MappingMode>, String> {
    match mode_arg {
        Some(value) => parse_mode_arg(value).map(Some),
        None => Ok(configured_mode),
    }
}

async fn run_mapping(
    config_path: String,
    mode_arg: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load(&config_path)?;
    let mode = match mode_from_sources(mode_arg.as_deref(), config.mapping_mode)? {
        Some(mode) => mode,
        None => select_mode()?,
    };

    // Device selection remains interactive; -c/-m only skip config/mode prompts.
    let device_name = select_device()?;
    start_mapping(config_path, device_name, mode).await
}

async fn start_cli_mapping(
    config_path: Option<String>,
    mode_arg: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Select configuration file
    let config_path = match config_path {
        Some(path) => path,
        None => select_config()?,
    };
    run_mapping(config_path, mode_arg).await
}

async fn load_local_mapping(
    config_path: Option<String>,
    mode_arg: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration from local path
    let config_path = match config_path {
        Some(path) => path,
        None => select_local_config()?,
    };
    run_mapping(config_path, mode_arg).await
}

/// Show main menu for configuration selection
async fn show_main_menu() -> Result<(), Box<dyn std::error::Error>> {
    println!("\n🎵 MIDI to Keyboard Mapper - Configuration Menu\n");

    let options = vec![
        "Use existing configuration (from configs/ folder)",
        "Create a new configuration file",
        "Load configuration from a custom location",
    ];

    let selected = Select::new("Choose configuration method:", options).prompt()?;

    match selected {
        "Use existing configuration (from configs/ folder)" => {
            // Use default flow
            start_cli_mapping(None, None).await
        }
        "Create a new configuration file" => {
            // Show create config flow and get the created filename
            match create_config_interactive().await {
                Ok(config_filename) => {
                    // Ask if user wants to use it now
                    let use_now = Select::new(
                        "Do you want to use this configuration now?",
                        vec!["Yes", "No"],
                    )
                    .prompt()?;

                    if use_now == "Yes" {
                        println!("\n🚀 Starting MIDI mapping...");
                        start_cli_mapping(Some(config_filename), None).await
                    } else {
                        println!("\n👍 Configuration saved. You can use it anytime with:");
                        println!("   osynic-midi start -c {}", config_filename);
                        Ok(())
                    }
                }
                Err(e) => Err(e),
            }
        }
        "Load configuration from a custom location" => {
            // Use load-local flow
            load_local_mapping(None, None).await
        }
        _ => Err("Invalid selection".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mode_names_case_insensitively() {
        assert_eq!(parse_mode_arg("Notes"), Ok(MappingMode::Notes));
        assert_eq!(parse_mode_arg(" octaves "), Ok(MappingMode::Octaves));
    }

    #[test]
    fn explicit_mode_overrides_config_mode() {
        assert_eq!(
            mode_from_sources(Some("notes"), Some(MappingMode::Octaves)),
            Ok(Some(MappingMode::Notes))
        );
    }

    #[test]
    fn config_mode_is_used_when_cli_mode_is_absent() {
        assert_eq!(
            mode_from_sources(None, Some(MappingMode::Octaves)),
            Ok(Some(MappingMode::Octaves))
        );
        assert_eq!(mode_from_sources(None, None), Ok(None));
    }

    #[test]
    fn invalid_mode_is_an_error() {
        let error = mode_from_sources(Some("bogus"), Some(MappingMode::Notes)).unwrap_err();
        assert!(error.contains("invalid mapping mode 'bogus'"), "{error}");
    }
}
