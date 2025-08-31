use std::borrow::Cow;

use axum::response::{IntoResponse, Response};
use thiserror::Error;

use crate::utils::{
    ContentTypeHeaderError, ErrorReason, ResponseBuilder, SerializeFormat,
    api_error_response::APIErrorResponse,
};

pub mod bad_request;
pub mod extensions;
pub mod ip_addr;
pub mod json;
pub mod request_body;
pub mod xml;
pub fn sanitize_string(s: String) -> Option<String> {
    if s.trim().is_empty() { None } else { Some(s) }
}
pub fn sanitize_string_return_trimmed(s: String) -> Option<String> {
    let s = s.trim();
    if s.is_empty() {
        None
    } else {
        Some(s.to_owned())
    }
}

#[derive(Debug, Error)]
#[error("{error}")]
pub struct SerializedBodyRejection {
    #[source]
    error: SerializedBodyRejectionError,
    content_type: SerializeFormat,
}
impl From<(SerializeFormat, SerializedBodyRejectionError)> for SerializedBodyRejection {
    fn from(value: (SerializeFormat, SerializedBodyRejectionError)) -> Self {
        Self {
            content_type: value.0,
            error: value.1,
        }
    }
}
impl From<(SerializeFormat, ContentTypeHeaderError)> for SerializedBodyRejection {
    fn from(value: (SerializeFormat, ContentTypeHeaderError)) -> Self {
        Self {
            content_type: value.0,
            error: SerializedBodyRejectionError::ContentTypeError(value.1),
        }
    }
}
impl IntoResponse for SerializedBodyRejection {
    fn into_response(self) -> Response {
        match self.error {
            SerializedBodyRejectionError::JsonDataError(err, path) => {
                let reason: ErrorReason =
                    ErrorReason::from(format!("Error Deserializing JSON: {err}"));
                let body = APIErrorResponse {
                    error: Some(err),
                    message: Cow::Borrowed(
                        "Failed to deserialize the JSON body into the target type",
                    ),
                    details: Some(path.to_string()),
                };
                ResponseBuilder::bad_request().extension(reason).json(&body)
            }
            SerializedBodyRejectionError::JsonSyntaxError(err) => {
                let reason: ErrorReason =
                    ErrorReason::from(format!("Error Deserializing JSON: {err}"));

                let body = APIErrorResponse::<(), _> {
                    error: Some(err),
                    message: Cow::Borrowed(
                        "Failed to deserialize the JSON body into the target type",
                    ),
                    details: None,
                };
                ResponseBuilder::bad_request().extension(reason).json(&body)
            }

            SerializedBodyRejectionError::ContentTypeError(err) => {
                let reason = ErrorReason::from(format!("Unexpected Content-Type: {err}"));
                let body = APIErrorResponse::<(), ()> {
                    error: None,
                    message: Cow::Owned(format!(
                        "Expected request with `Content-Type: {}`",
                        self.content_type
                    )),
                    details: None,
                };
                ResponseBuilder::unsupported_media_type()
                    .extension(reason)
                    .xml(&body)
            }
            other => {
                let error_reason = ErrorReason::from(other.to_string());
                let body = APIErrorResponse::<(), _> {
                    error: Some(other),
                    message: Cow::Borrowed(
                        "Failed to deserialize the JSON body into the target type",
                    ),
                    details: None,
                };
                ResponseBuilder::bad_request()
                    .extension(error_reason)
                    .json(&body)
            }
        }
    }
}

#[derive(Debug, Error)]
pub enum SerializedBodyRejectionError {
    #[error("Failed to deserialize the JSON body into the target type")]
    JsonDataError(serde_json::Error, serde_path_to_error::Path),
    #[error("Failed to parse the request body as JSON")]
    JsonSyntaxError(serde_json::Error),
    #[error("Failed to deserialize the XML body into the target type")]
    XmlDataError(quick_xml::de::DeError, serde_path_to_error::Path),
    #[error("Failed to parse the request body as XML")]
    XmlSyntaxError(quick_xml::de::DeError),
    #[error(transparent)]
    ContentTypeError(ContentTypeHeaderError),
    #[error("Failed to buffer the request body")]
    BytesRejection,
    #[error("Failed to buffer the request body")]
    BodyIoError,
}

pub mod serde_sanitize_string {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
    where
        D: Deserializer<'de>,
    {
        match Option::<String>::deserialize(deserializer)? {
            Some(s) => Ok(super::sanitize_string(s)),
            None => Ok(None),
        }
    }

    pub fn serialize<S>(s: &Option<String>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match s {
            Some(s) => {
                if s.trim().is_empty() {
                    serializer.serialize_none()
                } else {
                    serializer.serialize_some(s)
                }
            }
            None => serializer.serialize_none(),
        }
    }
}
pub mod serde_sanitize_string_keep_trimmed {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
    where
        D: Deserializer<'de>,
    {
        match Option::<String>::deserialize(deserializer)? {
            Some(s) => Ok(super::sanitize_string_return_trimmed(s)),
            None => Ok(None),
        }
    }

    pub fn serialize<S>(s: &Option<String>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match s {
            Some(s) => {
                let s = s.trim();
                if s.is_empty() {
                    serializer.serialize_none()
                } else {
                    serializer.serialize_some(s)
                }
            }
            None => serializer.serialize_none(),
        }
    }
}
#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct SomeThingThatTakesAnOptionString {
        #[serde(with = "crate::utils::serde_sanitize_string")]
        pub name: Option<String>,
    }
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct KeepTrimmed {
        #[serde(with = "crate::utils::serde_sanitize_string_keep_trimmed")]
        pub name: Option<String>,
    }
    #[test]
    pub fn test_deserialize() {
        let json = r#"{"name": "  "}"#;
        let deserialized: SomeThingThatTakesAnOptionString = serde_json::from_str(json).unwrap();
        assert_eq!(deserialized.name, None);
        let deserialized: KeepTrimmed = serde_json::from_str(json).unwrap();
        assert_eq!(deserialized.name, None);
    }
    #[test]
    pub fn test_deserialize_null() {
        let json = r#"{"name": null}"#;
        let deserialized: SomeThingThatTakesAnOptionString = serde_json::from_str(json).unwrap();
        assert_eq!(deserialized.name, None);
        let deserialized: KeepTrimmed = serde_json::from_str(json).unwrap();
        assert_eq!(deserialized.name, None);
    }

    #[test]
    pub fn test_serialize() {
        let thing = SomeThingThatTakesAnOptionString { name: None };
        let serialized = serde_json::to_string(&thing).unwrap();
        assert_eq!(serialized, r#"{"name":null}"#);
    }

    #[test]
    pub fn test_serialize_some() {
        let thing = SomeThingThatTakesAnOptionString {
            name: Some("  ".to_owned()),
        };
        let serialized = serde_json::to_string(&thing).unwrap();
        assert_eq!(serialized, r#"{"name":null}"#);
    }
    #[test]
    pub fn keeps_trimmed() {
        let json = r#"{"name": " some value "}"#;
        let deserialized: KeepTrimmed = serde_json::from_str(json).unwrap();

        assert_eq!(deserialized.name, Some("some value".to_owned()));

        let deserialized: SomeThingThatTakesAnOptionString = serde_json::from_str(json).unwrap();

        assert_eq!(deserialized.name, Some(" some value ".to_owned()));
    }
}
