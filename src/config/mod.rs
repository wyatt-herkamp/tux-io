use serde::{Deserialize, Serialize};
mod http;
pub use http::*;
use tux_io_lib::{database::config::DatabaseConfig, types::storage_unit::InvalidSize};
pub mod auth;
use crate::{config::max_upload::MaxUpload, logging::config::LoggingConfig};
pub mod max_upload;
pub mod s3;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Invalid size: {0}")]
    InvalidSize(#[from] InvalidSize),
    #[error(
        "Invalid max upload size. Expected a valid size or 'unlimited', error: {error}, got: {value}"
    )]
    InvalidMaxUpload { error: InvalidSize, value: String },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Mode {
    /// Debug Mode
    Debug,
    /// Release Mode
    Release,
}
impl Default for Mode {
    fn default() -> Self {
        #[cfg(debug_assertions)]
        return Self::Debug;
        #[cfg(not(debug_assertions))]
        return Self::Release;
    }
}
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct RuntimeConfig {
    pub thread_count: Option<usize>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(default)]
pub struct Config {
    pub mode: Mode,
    pub console: Option<HttpService>,
    pub service: HttpService,
    pub log: LoggingConfig,
    pub runtime: RuntimeConfig,
    pub database: DatabaseConfig,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode::default(),
            console: Some(HttpService::default()),
            service: HttpService {
                bind_address: "0.0.0.0".to_string(),
                port: 8081,
                host: None,
                tls: None,
                max_upload: MaxUpload::default(),
            },
            log: LoggingConfig::default(),
            runtime: RuntimeConfig::default(),
            database: DatabaseConfig::default(),
        }
    }
}
