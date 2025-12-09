use crate::config::Config;
use crate::validation_utils::validate_config;

pub struct ConfigValidator {
    config: Config,
}

impl ConfigValidator {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_config(&self.config)
    }
}