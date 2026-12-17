use std::{env, num::{NonZeroU16, NonZeroU32}};
use tracing::level_filters::LevelFilter;
use serde::{de, Deserializer, Deserialize};
use figment::{
    providers::{Env, Format, Toml},
    Figment,
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub database: DatabaseSettings,
    pub server: ServerSettings,
    pub logging: LoggingSettings,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerSettings {
    pub port: NonZeroU16,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatabaseSettings {
    pub max_connections: NonZeroU32,
    pub min_connections: NonZeroU32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoggingSettings {
    enabled: bool,
    #[serde(deserialize_with = "level_filter")]
    level: LevelFilter,

}

fn level_filter<'de, D>(d: D) -> Result<LevelFilter, D::Error> 
where D: Deserializer<'de> {
    String::deserialize(d)?
        .parse()
        .map_err(de::Error::custom)
}

pub fn load_configuration() -> Result<Settings, figment::Error> {
    Figment::new()
        .merge(Toml::file_exact("config.toml"))
        .merge(Env::prefixed("APP_").split("__"))
        .extract()
}

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("var error: {0}")]
    VarError(#[from] env::VarError),

    #[error("invalid profile")]
    InvalidProfile,
}

#[derive(Debug, Clone, Copy)]
pub enum Profile {
    Production,
    Development
}

const DEFAULT_PROFILE: Profile = Profile::Production;

pub fn load_profile() -> Result<Profile, ProfileError> {
    let env: Result<String, env::VarError> = env::var("PROFILE");
    if let Err(e) = env {
        return match e {
            env::VarError::NotPresent => Ok(DEFAULT_PROFILE),
            _ => Err(e.into())
        }
    }
    let env: String = env.unwrap();
    let profile: Profile = match env.as_str() {
        "PROD" => Profile::Production,
        "DEV" => Profile::Development,
        _ => return Err(ProfileError::InvalidProfile),
    };
    Ok(profile)
}
