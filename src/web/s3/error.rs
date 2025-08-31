use axum::response::IntoResponse;

use crate::utils::{ResponseBuilder, api_error_response::APIErrorResponse};

#[derive(thiserror::Error, Debug)]
pub enum S3ResponseError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
impl IntoResponse for S3ResponseError {
    fn into_response(self) -> axum::response::Response {
        match self {
            other => {
                let response = APIErrorResponse::<String, ()> {
                    message: format!("{}", other).into(),
                    details: None,
                    error: None,
                };
                ResponseBuilder::internal_server_error()
                    .error_reason(other.to_string())
                    .xml(&response)
            }
        }
    }
}
