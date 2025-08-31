use std::net::SocketAddr;

use axum::Router;
use tokio::net::TcpListener;
pub mod authorization;
pub mod bucket;
pub mod bucket_requests;
use crate::{config::HttpService, state::TuxIoState};
mod error;
pub use error::*;
pub async fn start_s3_service(http_service: HttpService, state: TuxIoState) -> anyhow::Result<()> {
    let router = Router::new();

    let listener = TcpListener::bind(http_service.bind_address).await?;
    tracing::debug!("listening on {}", listener.local_addr()?);
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
