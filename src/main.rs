mod config;
mod config_validation;
mod config_comparison;
mod drift_detection;
mod config_loader;
mod diff_generator;
mod validation_utils;

use config_validation::ConfigValidator;
use config_loader::load_config;

fn main() {
    let config = load_config("path/to/config").expect("Failed to load config");
    let validator = ConfigValidator::new(config);
    match validator.validate() {
        Ok(_) => println!("Config is valid"),
        Err(e) => println!("Config validation failed: {}", e),
    }
}