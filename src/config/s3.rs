use serde::{Deserialize, Serialize};
use tux_io_lib::types::{
    duration::ConfigDuration,
    storage_unit::{Size, StorageUnit},
};

use crate::config::{HttpService, max_upload::MaxUpload};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct S3Service {
    pub http: HttpService,
    /// If set, then the S3 Clients must use this region or else it will result in an Unauthorized Result
    pub region_name: Option<String>,
    /// If set, if a multipart upload is in progress for the specified duration, it will be aborted
    ///
    /// This can be overriden with `X-TUXIO_MAX_MULTIPART_AGE` header. Which can be set to a duration string or `ignore`
    pub max_multipart_age: Option<ConfigDuration>,
    /// If Set, then S3 Clients must use one of these hostnames or else it will result in an Unauthorized Result
    pub accepted_hostnames: Option<Vec<String>>,
    /// Configuration for setting up sub domains for S3 Buckets
    ///
    /// Note: Lots of S3 Clients will not support this and expect
    /// non official s3 services to not support custom DNS or Virtual Host Style pathing
    pub bucket_dns: Option<BucketDNS>,
}
impl Default for S3Service {
    fn default() -> Self {
        Self {
            http: HttpService {
                bind_address: "0.0.0.0".to_string(),
                port: 8081,
                host: None,
                tls: None,
                max_upload: MaxUpload::from(Size {
                    value: 5,
                    unit: StorageUnit::Gibibyte,
                }),
            },
            max_multipart_age: None,
            region_name: None,
            accepted_hostnames: None,
            bucket_dns: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BucketDNS {
    pub provider: DNSProvider,
    pub domain_prefix: String,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum DNSProvider {
    CloudFlare {},
}
/// A location on disk that a bucket can live
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DataLocation {
    /// Location Name Or ID.
    /// Do not change this if you have buckets that use this location
    pub id: String,
    pub path: std::path::PathBuf,
    /// The maximum size of the data location
    /// If set, the data location will be limited to this size
    ///
    /// If not set, the data location will be 90% of available space.
    pub size_limit: Option<Size>,
}
