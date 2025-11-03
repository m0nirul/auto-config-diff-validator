use std::fs;
use serde::Deserialize;
use std::error::Error;

#[derive(Deserialize, Debug)]
pub struct Config {
    pub setting1: String,
    pub setting2: i32,
}

pub fn load_config(file_path: &str) -> Result<Config, Box<dyn Error>> {
    let data = fs::read_to_string(file_path)?;
    let config: Config = toml::from_str(&data)?;
    Ok(config)
}