use std::fs::File;
use std::io::{self, Read};
use serde_json::Value;

pub fn load_config(file_path: &str) -> Result<Value, io::Error> {
    let mut file = File::open(file_path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let config: Value = serde_json::from_str(&contents)?;
    Ok(config)
}

pub fn validate_config(config: &Value) -> bool {
    // Placeholder for common validation logic
    true
}