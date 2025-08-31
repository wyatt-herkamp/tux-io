use std::borrow::Cow;

use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde_json::Value;

use super::{ErrorReason, ResponseBuilder, api_error_response::APIErrorResponse};

#[derive(Serialize)]
pub struct ConflictResponse {
    /// Field that caused the conflict
    pub field: Cow<'static, str>,
}

fn example() -> Value {
    let response: APIErrorResponse<&str, ()> = APIErrorResponse {
        message: "Conflict".into(),
        details: Some("Some_Field"),
        error: None,
    };
    serde_json::to_value(response).unwrap()
}

impl From<&'static str> for ConflictResponse {
    fn from(field: &'static str) -> Self {
        ConflictResponse {
            field: Cow::Borrowed(field),
        }
    }
}
impl From<String> for ConflictResponse {
    fn from(field: String) -> Self {
        ConflictResponse {
            field: Cow::Owned(field),
        }
    }
}

impl IntoResponse for ConflictResponse {
    fn into_response(self) -> Response {
        let response: APIErrorResponse<&str, ()> = APIErrorResponse {
            message: "Conflict".into(),
            details: Some(self.field.as_ref()),
            error: None,
        };

        ResponseBuilder::conflict()
            .extension(ErrorReason::from(format!(
                "Conflict on field: {}",
                self.field
            )))
            .json(&response)
    }
}
