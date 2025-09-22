use std::{fs, path::PathBuf, process::exit};

use clap::Parser;
use tempfile::Builder;

use crate::cli::Cli;

mod cli;
mod config;

const TMAM_TEMP_DIR: &str = "tmam_temp";

fn validate_folder(path: &PathBuf) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("Path is not a directory: {}", path.display()));
    }
    if fs::read_dir(path).is_err() {
        return Err(format!("Cannot read directory: {}", path.display()));
    }
    Ok(())
}

fn create_managed_dir(dir_name: &String, path: &PathBuf) -> Result<bool, String> {
    let managed_path = path.join(dir_name);

    if !managed_path.exists() {
        if let Err(e) = fs::create_dir(managed_path) {
            return Err(format!(
                "Failed to create managed dir {} in {:#?}: {}",
                dir_name, path, e
            ));
        }
        return Ok(true);
    }

    return Ok(false);
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        cli::Commands::Sync { config_path } => {
            if !cli.quiet {
                cli::log_header(
                    "CMD-SYNC",
                    "Starting file sync...",
                    0,
                    Some(cli::CLI_GREEN_HEADER),
                );
            }

            let temp_dir = match Builder::new().prefix(TMAM_TEMP_DIR).tempdir() {
                Ok(dir) => dir,
                Err(e) => {
                    cli::log_header(
                        "ERR",
                        &format!("Failed to create temporary file directory: {}", e),
                        0,
                        Some(cli::CLI_RED_HEADER),
                    );
                    exit(1);
                }
            };

            if !cli.quiet {
                cli::log_header(
                    "INFO",
                    format!("Created temporary directory at {:#?}", temp_dir.path()).as_str(),
                    0,
                    Some(cli::CLI_BLUE_HEADER),
                );
            }

            let config = match config::get_config(config_path) {
                Ok(config) => config,
                Err(e) => {
                    cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                    exit(1);
                }
            };

            if !cli.quiet {
                cli::log_header(
                    "INFO",
                    format!(
                        "Found {} item(s), and {} block(s) present in config",
                        config.items.len(),
                        config.blocks.len()
                    )
                    .as_str(),
                    0,
                    Some(cli::CLI_BLUE_HEADER),
                );
            }

            let trackmania_folder = PathBuf::from(&config.tm_path);

            if let Err(e) = validate_folder(&trackmania_folder) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            let blocks_folder_path = trackmania_folder.join("Blocks/");

            if let Err(e) = validate_folder(&blocks_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            let items_folder_path = trackmania_folder.join("Items/");

            if let Err(e) = validate_folder(&items_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            // Create managed directories
            
            if let Err(e) = create_managed_dir(&config.subdir_name, &items_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            if let Err(e) = create_managed_dir(&config.subdir_name, &blocks_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }
        }
    }

    exit(0);
}
