use std::time::Duration;

use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigDuration(pub Duration);

impl<'de> Deserialize<'de> for ConfigDuration {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let duration_str = String::deserialize(deserializer)?;

        let duration =
            humantime::parse_duration(&duration_str).map_err(serde::de::Error::custom)?;
        Ok(ConfigDuration(duration))
    }
}
impl Serialize for ConfigDuration {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let duration_str = humantime::format_duration(self.0).to_string();
        serializer.serialize_str(&duration_str)
    }
}
