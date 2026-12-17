mod deserializers;
use deserializers as drs;
pub mod profile;

use std::num::{NonZeroU16, NonZeroU32};
use tracing::level_filters::LevelFilter;
use serde::{Deserialize};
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
    pub enabled: bool,
    #[serde(deserialize_with = "drs::level_filter")]
    pub level: LevelFilter,
}

pub fn load_configuration() -> Result<Settings, figment::Error> {
    Figment::new()
        .merge(Toml::file_exact("config.toml"))
        .merge(Env::prefixed("APP_").split("__"))
        .extract()
}
