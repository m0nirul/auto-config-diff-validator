use crate::validation_utils::{load_config, validate_config};
use serde_json::Value;

pub fn validate(file_path: &str) -> bool {
    match load_config(file_path) {
        Ok(config) => validate_config(&config),
        Err(_) => false,
    }
}