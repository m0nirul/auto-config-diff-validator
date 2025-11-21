use crate::config_comparison::ConfigComparison;
use crate::config::Config;

pub fn generate_diff(config1: &Config, config2: &Config) -> String {
    let comparison = ConfigComparison::new(config1, config2);
    comparison.generate_diff()
}