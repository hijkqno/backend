use std::num::NonZeroU16;
use serde::Deserialize;
use figment::{
    providers::{Env, Format, Toml},
    Figment,
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub port: NonZeroU16
}

pub fn load_configuration() -> Result<Settings, figment::Error> {
    Figment::new()
        .merge(Toml::file_exact("config.toml"))
        .merge(Env::prefixed("APP_").split("__"))
        .extract()
}
