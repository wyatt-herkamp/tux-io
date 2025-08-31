use std::sync::Arc;

use tux_io_lib::database::prelude::PgPool;

use crate::{utils::ip_addr::HasForwardedHeader, web::s3::bucket::BucketState};
mod metrics;
pub use metrics::*;
#[derive(Debug)]
pub struct StateInner {
    pub metrics: AppMetrics,
}
#[derive(Debug, Clone)]
pub struct TuxIoState {
    pub inner: Arc<StateInner>,
    pub database: PgPool,
}
impl TuxIoState {
    pub fn new(database: PgPool) -> Self {
        Self {
            inner: Arc::new(StateInner {
                metrics: AppMetrics::default(),
            }),
            database,
        }
    }
    pub fn bucket_from_url(&self, url: &http::Uri) -> Option<BucketState> {
        let host = url.host()?;
        let host = host.strip_suffix(".s3.amazonaws.com").or(Some(host))?;
        Some(BucketState {
            name: host.to_string(),
        })
    }
}

impl HasForwardedHeader for TuxIoState {
    fn forwarded_header(&self) -> Option<&http::HeaderName> {
        None
    }
}
