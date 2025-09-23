use std::{
    fs::{self},
    path::PathBuf,
    process::exit,
};

use clap::Parser;
use reqwest::header::USER_AGENT;
use tempfile::Builder;

use crate::cli::Cli;

mod cli;
mod config;
mod download;

const TMAM_TEMP_DIR: &str = "tmam_temp";
const IX_BASE_URL: &str = "https://item.mania.exchange/";
const IX_DOWNLOAD_PATH: &str = "set/download/";

const APP_USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"),);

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

fn reset_managed_dir(dir_name: &String, path: &PathBuf) -> Result<(), String> {
    let managed_path = path.join(dir_name);

    if managed_path.exists() {
        if let Err(e) = fs::remove_dir_all(&managed_path) {
            return Err(format!(
                "Failed to clear managed dir {}: {}",
                managed_path.display(),
                e
            ));
        }
    }

    if let Err(e) = fs::create_dir(managed_path) {
        return Err(format!(
            "Failed to create managed dir {} in {}: {}",
            dir_name,
            path.display(),
            e
        ));
    }

    Ok(())
}

#[tokio::main]
async fn main() {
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

            if !cli.quiet {
                cli::log_header(
                    "INFO",
                    format!(
                        "Resetting managed directories with name '{}'...",
                        &config.subdir_name
                    )
                    .as_str(),
                    0,
                    Some(cli::CLI_BLUE_HEADER),
                );
            }

            if let Err(e) = reset_managed_dir(&config.subdir_name, &items_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            if let Err(e) = reset_managed_dir(&config.subdir_name, &blocks_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            let client = match reqwest::Client::builder()
                .user_agent(APP_USER_AGENT)
                .build()
            {
                Ok(client) => client,
                Err(e) => {
                    cli::log_header(
                        "ERR",
                        format!("Failed to create http client '{}'...", &e).as_str(),
                        0,
                        Some(cli::CLI_RED_HEADER),
                    );
                    exit(1);
                }
            };

            let temp_dir_path = temp_dir.path().to_path_buf();

            if !cli.quiet {
                cli::log_header(
                    "CMD-SYNC",
                    format!("Downloading {} item(s)", &config.items.len(),).as_str(),
                    0,
                    Some(cli::CLI_GREEN_HEADER),
                );
            }

            for item in config.items {
                if let Err(e) = download::download(
                    &client,
                    &(IX_BASE_URL.to_owned() + IX_DOWNLOAD_PATH + &item),
                    &temp_dir_path.join(&(item.clone() + ".zip")),
                )
                .await
                {
                    cli::log_header(
                        "ERR",
                        format!("Failed to download item with id '{}': {}", item, &e).as_str(),
                        0,
                        Some(cli::CLI_RED_HEADER),
                    );
                }
            }

            if !cli.quiet {
                cli::log_header(
                    "CMD-SYNC",
                    format!("Downloading {} block(s)", &config.blocks.len(),).as_str(),
                    0,
                    Some(cli::CLI_GREEN_HEADER),
                );
            }

            for item in config.blocks {
                if let Err(e) = download::download(
                    &client,
                    &(IX_BASE_URL.to_owned() + IX_DOWNLOAD_PATH + &item),
                    &temp_dir_path.join(&(item.clone() + ".zip")),
                )
                .await
                {
                    cli::log_header(
                        "ERR",
                        format!("Failed to download block with id '{}': {}", item, &e).as_str(),
                        0,
                        Some(cli::CLI_RED_HEADER),
                    );
                }
            }

            if !cli.quiet {
                cli::log_header("CMD-SYNC", "Done!", 0, Some(cli::CLI_GREEN_HEADER));
            }
        }
    }

    exit(0);
}
