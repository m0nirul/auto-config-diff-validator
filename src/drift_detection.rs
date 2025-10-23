use crate::config::Config;
use crate::config_comparison::compare_configs;

pub struct DriftDetection;

impl DriftDetection {
    pub fn new() -> Self {
        DriftDetection
    }

    pub fn detect_drift(&self, config1: &Config, config2: &Config) -> bool {
        let differences = compare_configs(config1, config2);
        !differences.is_empty()
    }
}