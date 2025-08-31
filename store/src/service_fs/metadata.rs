use http::HeaderName;

pub const CREATED_AT: HeaderName = HeaderName::from_static("x-tuxio-created-at");
pub const ETAG_PROVIDER: HeaderName = HeaderName::from_static("x-tuxio-etag-provider");
