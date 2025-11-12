use std::fs;
use std::io::Read;
use serde::Deserialize;
use std::error::Error;

pub fn load_config<T>(path: &str) -> Result<T, Box<dyn Error>>
where
    T: for<'a> Deserialize<'a>,
{
    let mut file = fs::File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let config: T = toml::from_str(&contents)?;
    Ok(config)
}