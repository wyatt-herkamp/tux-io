use axum::{
    body::Bytes,
    extract::{FromRequest, Request},
};
use derive_more::{AsRef, Deref, From};
use http::header::CONTENT_TYPE;
use quick_xml::DeError;
use serde::de::DeserializeOwned;
use tracing::{Level, event};

use crate::utils::{
    ContentTypeHeaderError, SerializeFormat, SerializedBodyRejection, SerializedBodyRejectionError,
};

/// The same as [axum::Json] but with logging of errors and formatted error responses
#[derive(Debug, Clone, Copy, Default, Deref, AsRef, From)]
pub struct XmlBody<T>(pub T);

impl<T, S> FromRequest<S> for XmlBody<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = SerializedBodyRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let content_type_header = req.headers().get(CONTENT_TYPE).ok_or_else(|| {
            SerializedBodyRejection::from((
                SerializeFormat::Xml,
                ContentTypeHeaderError::MissingContentTypeHeader,
            ))
        })?;
        let serialize_format = SerializeFormat::try_from(content_type_header)
            .map_err(|err| SerializedBodyRejection::from((SerializeFormat::Xml, err)))?;
        if serialize_format != SerializeFormat::Xml {
            event!(Level::TRACE, expected = %SerializeFormat::Xml, actual = %serialize_format, "Unexpected `Content-Type` header");
            let expected_error = ContentTypeHeaderError::UnexpectedContentType {
                expected: SerializeFormat::Xml,
                actual: serialize_format,
            };
            return Err(SerializedBodyRejection::from((
                SerializeFormat::Xml,
                expected_error,
            )));
        }
        let bytes = Bytes::from_request(req, state).await.map_err(|err| {
            event!(Level::DEBUG, error = ?err, "Failed to buffer the request body");
            SerializedBodyRejection::from((
                SerializeFormat::Xml,
                SerializedBodyRejectionError::BytesRejection,
            ))
        })?;
        Self::from_bytes(&bytes)
    }
}

impl<T> XmlBody<T>
where
    T: DeserializeOwned,
{
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SerializedBodyRejection> {
        let deserializer = &mut quick_xml::de::Deserializer::from_reader(bytes);

        let value = match serde_path_to_error::deserialize(deserializer) {
            Ok(value) => value,
            Err(err) => {
                let path = err.path().clone();
                let inner = err.into_inner();
                let classification = QuickXmlErrorCategory::from(&inner);
                event!(Level::DEBUG, error = %inner, classification = ?classification, "Failed to deserialize the XML body into the target type");
                let rejection = match classification {
                    QuickXmlErrorCategory::Data => {
                        SerializedBodyRejectionError::XmlDataError(inner, path)
                    }
                    QuickXmlErrorCategory::Syntax => {
                        SerializedBodyRejectionError::XmlSyntaxError(inner)
                    }
                    QuickXmlErrorCategory::Io => {
                        // This should never happen because we are deserializing from a slice
                        //  This one is actually reported as an error because. This should never happen
                        event!(Level::ERROR, error = %inner, "Failed to buffer the request body.");
                        SerializedBodyRejectionError::BodyIoError
                    }
                };
                return Err(SerializedBodyRejection::from((
                    SerializeFormat::Xml,
                    rejection,
                )));
            }
        };

        Ok(XmlBody(value))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum QuickXmlErrorCategory {
    Data,
    Syntax,
    Io,
}
impl From<&quick_xml::de::DeError> for QuickXmlErrorCategory {
    fn from(value: &quick_xml::de::DeError) -> Self {
        match value {
            DeError::InvalidXml(quick_xml::Error::Io(_)) => QuickXmlErrorCategory::Io,
            DeError::InvalidXml(_) => QuickXmlErrorCategory::Syntax,
            _ => {
                // This includes:
                // - EndOfStream
                // - Custom
                // - Serde
                QuickXmlErrorCategory::Data
            }
        }
    }
}
