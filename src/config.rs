use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    pub file_path: String,
    pub compare_method: String,
}

impl Config {
    pub fn new(file_path: String, compare_method: String) -> Self {
        Config {
            file_path,
            compare_method,
        }
    }
}