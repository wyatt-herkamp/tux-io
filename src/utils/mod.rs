use std::{path::PathBuf, sync::Arc};

use anyhow::Context;
use axum::body::Bytes;
use digestible::{Digester, Digestible, IntoBase64, byteorder::NativeEndian};
use http::HeaderValue;
use sha2::Digest;
pub mod requests;
pub mod response;
pub use response::*;
pub mod header;
pub mod other;
pub mod request_logging;
pub use requests::*;
mod content_type;
pub use content_type::*;

use self::builder::error::ResponseBuildError;

pub fn generate_etag(data: &impl Digestible) -> Result<HeaderValue, ResponseBuildError> {
    let hasher = sha2::Sha256::new().into_base64();
    let result = hasher.digest::<NativeEndian>(data);

    Ok(HeaderValue::try_from(result)?)
}
pub fn unwrap_path_or_default(path: &Option<PathBuf>, name: &str) -> anyhow::Result<PathBuf> {
    let working_directory = std::env::current_dir().context("No Working Directory")?;

    let path = path.clone().unwrap_or_else(|| working_directory.join(name));
    if !path.exists() {
        std::fs::create_dir(&path)?;
    }
    Ok(path)
}
pub fn unwrap_file_path_or_default(path: &Option<PathBuf>, name: &str) -> anyhow::Result<PathBuf> {
    let working_directory = std::env::current_dir().context("No Working Directory")?;

    let path = path.clone().unwrap_or_else(|| working_directory.join(name));

    Ok(path)
}

pub trait ArcSliceExt<T> {
    fn into_arc_slice(self) -> Arc<[T]>;
}
impl<T> ArcSliceExt<T> for Vec<T> {
    fn into_arc_slice(self) -> Arc<[T]> {
        self.into_boxed_slice().into()
    }
}
impl ArcSliceExt<u8> for Bytes {
    fn into_arc_slice(self) -> Arc<[u8]> {
        self.to_vec().into_boxed_slice().into()
    }
}
