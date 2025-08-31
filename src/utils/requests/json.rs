use axum::{
    body::Bytes,
    extract::{FromRequest, Request},
};
use derive_more::{AsRef, Deref, From};
use http::header::CONTENT_TYPE;
use serde::de::DeserializeOwned;
use tracing::{Level, event};

use crate::utils::{
    ContentTypeHeaderError, SerializeFormat, SerializedBodyRejection, SerializedBodyRejectionError,
};

/// The same as [axum::Json] but with logging of errors and formatted error responses
#[derive(Debug, Clone, Copy, Default, Deref, AsRef, From)]
pub struct JsonBody<T>(pub T);

impl<T, S> FromRequest<S> for JsonBody<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = SerializedBodyRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let content_type_header = req.headers().get(CONTENT_TYPE).ok_or_else(|| {
            SerializedBodyRejection::from((
                SerializeFormat::Json,
                ContentTypeHeaderError::MissingContentTypeHeader,
            ))
        })?;
        let serialize_format = SerializeFormat::try_from(content_type_header)
            .map_err(|err| SerializedBodyRejection::from((SerializeFormat::Json, err)))?;
        if serialize_format != SerializeFormat::Json {
            event!(Level::TRACE, expected = %SerializeFormat::Json, actual = %serialize_format, "Unexpected `Content-Type` header");
            let expected_error = ContentTypeHeaderError::UnexpectedContentType {
                expected: SerializeFormat::Json,
                actual: serialize_format,
            };
            return Err(SerializedBodyRejection::from((
                SerializeFormat::Json,
                expected_error,
            )));
        }

        let bytes = Bytes::from_request(req, state).await.map_err(|err| {
            event!(Level::DEBUG, error = ?err, "Failed to buffer the request body");
            SerializedBodyRejection::from((
                SerializeFormat::Json,
                SerializedBodyRejectionError::BytesRejection,
            ))
        })?;
        Self::from_bytes(&bytes)
    }
}

impl<T> JsonBody<T>
where
    T: DeserializeOwned,
{
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SerializedBodyRejection> {
        let deserializer = &mut serde_json::Deserializer::from_slice(bytes);

        let value = match serde_path_to_error::deserialize(deserializer) {
            Ok(value) => value,
            Err(err) => {
                let path = err.path().clone();
                let inner = err.into_inner();
                let classification = inner.classify();
                event!(Level::DEBUG, error = %inner, classification = ?classification, "Failed to deserialize the JSON body into the target type");
                let rejection = match inner.classify() {
                    serde_json::error::Category::Data => {
                        SerializedBodyRejectionError::JsonDataError(inner, path)
                    }
                    serde_json::error::Category::Syntax | serde_json::error::Category::Eof => {
                        SerializedBodyRejectionError::JsonSyntaxError(inner)
                    }
                    serde_json::error::Category::Io => {
                        // This should never happen because we are deserializing from a slice
                        //  This one is actually reported as an error because. This should never happen
                        event!(Level::ERROR, error = %inner, "Failed to buffer the request body.");
                        SerializedBodyRejectionError::BodyIoError
                    }
                };
                return Err(SerializedBodyRejection::from((
                    SerializeFormat::Json,
                    rejection,
                )));
            }
        };

        Ok(JsonBody(value))
    }
}
