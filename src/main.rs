use clap::Parser;
use tempfile::Builder;

use crate::cli::Cli;

mod cli;
mod config;

const TMAM_TEMP_DIR: &str = "tmam_temp";

fn main() -> Result<(), String> {
    let cli = Cli::parse();

    match cli.command {
        cli::Commands::Sync {} => {
            if !cli.quiet {
                cli::log_header(
                    "CMD-SYNC",
                    "Starting file sync...",
                    0,
                    Some(cli::CLI_BLUE_HEADER),
                );
            }

            let temp_dir = Builder::new().prefix(TMAM_TEMP_DIR).tempdir();

            if let Err(e) = temp_dir {
                cli::log_header(
                    "ERR",
                    format!("Failed to create temporary file directory: {}", e).as_str(),
                    0,
                    Some(cli::CLI_RED_HEADER),
                );
                return Err(e.to_string());
            }
        }
    }

    Ok(())
}
