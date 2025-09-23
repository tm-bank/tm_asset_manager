use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub subdir_name: String,
    pub tm_path: String,
    pub blocks: Vec<String>,
    pub macroblocks: Vec<String>,
    pub items: Vec<String>,
}

pub fn get_config(config_file_path: PathBuf) -> Result<Config, String> {
    let config_file_contents = match fs::read_to_string(config_file_path) {
        Ok(content) => content,
        Err(e) => return Err(format!("Failed to read config file: {}", e)),
    };

    let config: Config = match serde_yaml::from_str(&config_file_contents) {
        Ok(config) => config,
        Err(e) => return Err(format!("Invalid configuration file: {}", e)),
    };

    Ok(config)
}
