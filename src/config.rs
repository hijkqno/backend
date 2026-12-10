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

#[derive(Debug, Clone, Copy)]
pub enum Profile {
    Production,
    Development
}

pub fn load_profile() -> Option<Profile> {
    let env: String = std::env::var("APP_PROFILE").ok()?;
    let profile: Profile = match env.as_str() {
        "PROD" => Profile::Production,
        "DEV" => Profile::Development,
        _ => return None,
    };
    Some(profile)
}
