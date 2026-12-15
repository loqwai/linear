use derive_error::Error;
use serde::{Deserialize, Serialize};
use std::{
    env::{self},
    fs,
};

#[derive(Deserialize, Serialize, Debug)]
pub(crate) struct Config {
    pub(crate) api_key: String,
    pub(crate) team_name: String,
    pub(crate) current_issue: Option<String>,
    pub(crate) label: Option<String>,
}

#[derive(Debug, Error)]
pub(crate) enum GetConfigError {
    EnvVarError(env::VarError),
    FileReadError(std::io::Error),
    ParseError(toml::de::Error),
}

pub(crate) fn get_config() -> Result<Config, GetConfigError> {
    let home = env::var("HOME")?;
    let file_path = format!("{}/.config/linear/config.toml", home);

    let config_str = fs::read_to_string(file_path)?;
    let config: Config = toml::from_str(&config_str)?;

    return Ok(config);
}

#[derive(Debug, Error)]
pub(crate) enum StoreConfigError {
    EnvVarError(env::VarError),
    SerializeError(toml::ser::Error),
    FileWriteError(std::io::Error),
}

pub(crate) fn store_config(config: &Config) -> Result<(), StoreConfigError> {
    let home = env::var("HOME")?;
    let file_path = format!("{}/.config/linear/config.toml", home);

    let config_str = toml::to_string(config)?;
    fs::write(file_path, config_str)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod when_label_is_set {
        use super::*;

        fn config() -> Config {
            toml::from_str("api_key = \"key\"\nteam_name = \"Team\"\nlabel = \"Bug\"\n").unwrap()
        }

        #[test]
        fn it_parses_the_label() {
            assert_eq!(config().label, Some("Bug".to_string()));
        }
    }
}
