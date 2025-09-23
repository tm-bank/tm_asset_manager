use std::{path::PathBuf, process::exit};

use clap::Parser;
use tempfile::Builder;

use crate::cli::Cli;

mod cli;
mod config;
mod download;
mod manager;

const TMAM_TEMP_DIR: &str = "tmam_temp";
const IX_BASE_URL: &str = "https://item.mania.exchange/";
const IX_DOWNLOAD_PATH: &str = "set/download/";

const APP_USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"),);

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

            if let Err(e) = manager::validate_folder(&trackmania_folder) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            let blocks_folder_path = trackmania_folder.join("Blocks/");

            if let Err(e) = manager::validate_folder(&blocks_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            let items_folder_path = trackmania_folder.join("Items/");

            if let Err(e) = manager::validate_folder(&items_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            let macroblocks_folder_path = blocks_folder_path.join("Stadium/");

            if let Err(e) = manager::validate_folder(&macroblocks_folder_path) {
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

            if let Err(e) = manager::reset_managed_dir(&config.subdir_name, &items_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            if let Err(e) = manager::reset_managed_dir(&config.subdir_name, &blocks_folder_path) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }

            if let Err(e) =
                manager::reset_managed_dir(&config.subdir_name, &macroblocks_folder_path)
            {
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

            let managed_items_path = items_folder_path.join(&config.subdir_name);
            let managed_blocks_path = blocks_folder_path.join(&config.subdir_name);
            let managed_macroblocks_path = macroblocks_folder_path.join(&config.subdir_name);

            if !cli.quiet {
                cli::log_header(
                    "CMD-SYNC",
                    format!("Downloading {} item(s)", &config.items.len(),).as_str(),
                    0,
                    Some(cli::CLI_GREEN_HEADER),
                );
            }

            for item in config.items {
                let file_path = &temp_dir_path.join(&(item.clone() + ".zip"));
                if let Err(e) = download::download(
                    &client,
                    &(IX_BASE_URL.to_owned() + IX_DOWNLOAD_PATH + &item),
                    file_path,
                )
                .await
                {
                    cli::log_header(
                        "ERR",
                        format!("Failed to download item with id '{}': {}", item, &e).as_str(),
                        0,
                        Some(cli::CLI_RED_HEADER),
                    );
                } else {
                    if let Err(e) = manager::extract_archive(file_path, &managed_items_path) {
                        cli::log_header(
                            "ERR",
                            format!("Failed to extract archive: {}", &e).as_str(),
                            0,
                            Some(cli::CLI_RED_HEADER),
                        );
                        exit(1);
                    }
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
                let file_path = &temp_dir_path.join(&(item.clone() + ".zip"));
                if let Err(e) = download::download(
                    &client,
                    &(IX_BASE_URL.to_owned() + IX_DOWNLOAD_PATH + &item),
                    file_path,
                )
                .await
                {
                    cli::log_header(
                        "ERR",
                        format!("Failed to download block with id '{}': {}", item, &e).as_str(),
                        0,
                        Some(cli::CLI_RED_HEADER),
                    );
                    exit(1);
                } else {
                    if let Err(e) = manager::extract_archive(file_path, &managed_blocks_path) {
                        cli::log_header(
                            "ERR",
                            format!("Failed to extract archive: {}", &e).as_str(),
                            0,
                            Some(cli::CLI_RED_HEADER),
                        );
                        exit(1);
                    }
                }
            }

            if !cli.quiet {
                cli::log_header(
                    "CMD-SYNC",
                    format!("Downloading {} macroblock(s)", &config.macroblocks.len(),).as_str(),
                    0,
                    Some(cli::CLI_GREEN_HEADER),
                );
            }

            for item in config.macroblocks {
                let file_path = &temp_dir_path.join(&(item.clone() + ".zip"));
                if let Err(e) = download::download(
                    &client,
                    &(IX_BASE_URL.to_owned() + IX_DOWNLOAD_PATH + &item),
                    file_path,
                )
                .await
                {
                    cli::log_header(
                        "ERR",
                        format!("Failed to download macroblock with id '{}': {}", item, &e)
                            .as_str(),
                        0,
                        Some(cli::CLI_RED_HEADER),
                    );
                    exit(1);
                } else {
                    if let Err(e) = manager::extract_archive(file_path, &managed_macroblocks_path) {
                        cli::log_header(
                            "ERR",
                            format!("Failed to extract archive: {}", &e).as_str(),
                            0,
                            Some(cli::CLI_RED_HEADER),
                        );
                        exit(1);
                    }
                }
            }

            if !cli.quiet {
                cli::log_header("CMD-SYNC", "Done!", 0, Some(cli::CLI_GREEN_HEADER));
            }
        }
    }

    exit(0);
}
