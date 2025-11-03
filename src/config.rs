pub mod config_loader;

pub use config_loader::Config;

pub fn get_config() -> Config {
    config_loader::load_config("config.toml").expect("Failed to load config")
}