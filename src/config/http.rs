use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::max_upload::MaxUpload;
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct HttpService {
    pub bind_address: String,
    pub port: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<Vec<String>>,
    pub tls: Option<TlsConfig>,

    pub max_upload: MaxUpload,
}
impl Default for HttpService {
    fn default() -> Self {
        Self {
            bind_address: "0.0.0.0".to_string(),
            port: 8080,
            host: None,
            tls: None,
            max_upload: MaxUpload::default(),
        }
    }
}
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct TlsConfig {
    pub private_key: PathBuf,
    pub certificate_chain: PathBuf,
}
