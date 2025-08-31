use axum::response::{IntoResponse, Response};
use http::HeaderValue;
use serde::Serialize;
use thiserror::Error;
use tux_io_lib::auth::permissions::Permissions;

use crate::utils::{ResponseBuilder, api_error_response::APIErrorResponse};
pub const JSON_MEDIA_TYPE: HeaderValue = HeaderValue::from_static("application/json");
pub const PLAIN_TEXT_MEDIA_TYPE: HeaderValue = HeaderValue::from_static("text/plain");
pub const MISSING_PERMISSION_MESSAGE: &str = "Missing Permission";
/// Status Code: 403 Forbidden
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Error)]
#[error("Missing Permission: {0}")]
pub struct MissingPermission(pub Permissions);

impl From<Permissions> for MissingPermission {
    fn from(permission: Permissions) -> Self {
        MissingPermission(permission)
    }
}
impl IntoResponse for MissingPermission {
    fn into_response(self) -> Response {
        let body: APIErrorResponse<Permissions, ()> = APIErrorResponse {
            message: "Missing Permission".into(),
            details: Some(self.0),
            error: None,
        };
        ResponseBuilder::forbidden()
            .error_reason(format!("Missing Permission {}", self.0))
            .json(&body)
    }
}
