use axum::{
    extract::{FromRef, FromRequestParts},
    response::{IntoResponse, Response},
};
use http::{HeaderValue, header::ToStrError, request::Parts};
use tracing::{Level, event};

use crate::utils::ResponseBuilder;

#[derive(Debug, thiserror::Error)]
pub enum ContentTypeHeaderError {
    #[error("Expected Content-Type header")]
    MissingContentTypeHeader,
    #[error("Failed to convert Content-Type header to string {0}")]
    ToStrError(ToStrError),
    #[error("Failed to parse Content-Type header as MIME type {0}")]
    FailedToParseMime(mime::FromStrError),
    #[error("Unexpected Content-Type header {0} expected application/json or application/xml")]
    UnexpectedContentTypeMime(mime::Mime),
    #[error("Unexpected Content-Type header  expected {expected} found {actual}")]
    UnexpectedContentType {
        expected: SerializeFormat,
        actual: SerializeFormat,
    },
}
impl IntoResponse for ContentTypeHeaderError {
    fn into_response(self) -> Response {
        match self {
            ContentTypeHeaderError::MissingContentTypeHeader => {
                ResponseBuilder::bad_request().body("Missing Content-Type header")
            }
            ContentTypeHeaderError::ToStrError(err) => ResponseBuilder::bad_request().body(
                format!("Failed to convert Content-Type header to string: {}", err),
            ),
            ContentTypeHeaderError::FailedToParseMime(err) => ResponseBuilder::bad_request().body(
                format!("Failed to parse Content-Type header as MIME type: {}", err),
            ),
            ContentTypeHeaderError::UnexpectedContentTypeMime(mime) => {
                ResponseBuilder::bad_request()
                    .body(format!("Unexpected Content-Type header: {}", mime))
            }
            ContentTypeHeaderError::UnexpectedContentType { expected, actual } => {
                ResponseBuilder::bad_request().body(format!(
                    "Unexpected Content-Type header: expected {}, found {}",
                    expected, actual
                ))
            }
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerializeFormat {
    Json,
    Xml,
}
impl<S> FromRequestParts<S> for SerializeFormat
where
    S: FromRef<S>,
{
    type Rejection = ContentTypeHeaderError;

    #[doc = " Perform the extraction."]
    fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let content_type_header = parts
            .headers
            .get("Content-Type")
            .ok_or(ContentTypeHeaderError::MissingContentTypeHeader);
        async move {
            let header = content_type_header?;
            SerializeFormat::try_from(header.clone())
        }
    }
}
impl From<SerializeFormat> for HeaderValue {
    fn from(value: SerializeFormat) -> Self {
        match value {
            SerializeFormat::Json => HeaderValue::from_static("application/json"),
            SerializeFormat::Xml => HeaderValue::from_static("application/xml"),
        }
    }
}
impl std::fmt::Display for SerializeFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SerializeFormat::Json => write!(f, "application/json"),
            SerializeFormat::Xml => write!(f, "application/xml"),
        }
    }
}
impl TryFrom<HeaderValue> for SerializeFormat {
    type Error = ContentTypeHeaderError;

    fn try_from(value: HeaderValue) -> Result<Self, Self::Error> {
        Self::try_from(&value)
    }
}
impl TryFrom<&HeaderValue> for SerializeFormat {
    type Error = ContentTypeHeaderError;

    fn try_from(value: &HeaderValue) -> Result<Self, Self::Error> {
        let content_type = match value.to_str() {
            Ok(v) => v,
            Err(err) => {
                event!(Level::TRACE, error = %err, "Failed to parse `Content-Type` header");
                return Err(ContentTypeHeaderError::ToStrError(err));
            }
        };
        let mime = match content_type.parse::<mime::Mime>() {
            Ok(v) => v,
            Err(err) => {
                event!(Level::TRACE, error = %err, "Failed to parse `Content-Type` header");
                return Err(ContentTypeHeaderError::FailedToParseMime(err));
            }
        };
        event!(Level::TRACE, content_type = %content_type, "Parsed `Content-Type` header");
        if mime.type_() != "application" {
            return Err(ContentTypeHeaderError::UnexpectedContentTypeMime(mime));
        }
        if mime.subtype() == "json" || mime.suffix().is_some_and(|name| name == "json") {
            Ok(SerializeFormat::Json)
        } else if mime.subtype() == "xml" || mime.suffix().is_some_and(|name| name == "xml") {
            Ok(SerializeFormat::Xml)
        } else {
            Err(ContentTypeHeaderError::UnexpectedContentTypeMime(mime))
        }
    }
}
