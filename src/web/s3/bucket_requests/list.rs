use axum::{
    extract::{Query, State},
    response::Response,
};
use serde::Deserialize;
use tracing::instrument;
use tux_io_s3_types::list::ListType;

use crate::{
    state::TuxIoState,
    utils::ResponseBuilder,
    web::s3::{S3ResponseError, authorization::S3Authentication, bucket::BucketState},
};

#[derive(Debug, Clone, Deserialize)]

pub struct ListObjectsQueryParams {
    pub list_type: ListType,
    pub continuation_token: Option<String>,
    pub delimiter: Option<String>,
    pub prefix: String,
    pub fetch_owner: Option<bool>,
    #[serde(default = "default_max_keys")]
    pub max_keys: u32,
}
fn default_max_keys() -> u32 {
    1000
}
#[instrument]
async fn list_objects(
    auth: S3Authentication,
    bucket: BucketState,
    Query(params): Query<ListObjectsQueryParams>,
    state: State<TuxIoState>,
) -> Result<Response, S3ResponseError> {
    Ok(ResponseBuilder::ok().empty())
}
