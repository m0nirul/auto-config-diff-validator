use crate::config_loader::load_config;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Config {
    pub setting1: String,
    pub setting2: i32,
}

impl Config {
    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        load_config(path)
    }
}