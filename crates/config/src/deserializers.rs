use serde::{de, Deserializer, Deserialize};
use tracing::level_filters::LevelFilter;

pub fn level_filter<'de, D>(d: D) -> Result<LevelFilter, D::Error> 
where D: Deserializer<'de> {
    String::deserialize(d)?
        .parse()
        .map_err(de::Error::custom)
}
