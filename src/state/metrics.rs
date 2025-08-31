use opentelemetry::{
    InstrumentationScope, global,
    metrics::{Histogram, UpDownCounter},
};

#[derive(Debug, Clone, Default)]
pub struct AppMetrics {
    pub http: HttpMetrics,
}

#[derive(Debug, Clone)]
pub struct HttpMetrics {
    pub request_size_bytes: Histogram<u64>,
    pub response_size_bytes: Histogram<u64>,
    pub request_duration: Histogram<f64>,
}
impl Default for HttpMetrics {
    fn default() -> Self {
        let meter = global::meter_with_scope(
            InstrumentationScope::builder("thd_helper.http")
                .with_schema_url("https://opentelemetry.io/docs/specs/semconv/http/http-metrics")
                .with_version(env!("CARGO_PKG_VERSION"))
                .build(),
        );

        Self {
            request_size_bytes: meter
                .u64_histogram("http.server.request.body.size")
                .with_unit("By")
                .build(),
            response_size_bytes: meter
                .u64_histogram("http.server.response.body.size")
                .with_unit("By")
                .build(),
            request_duration: meter
                .f64_histogram("http.server.request.duration")
                .with_unit("s")
                .with_boundaries(vec![
                    0.005, 0.01, 0.025, 0.05, 0.075, 0.1, 0.25, 0.5, 0.75, 1f64, 2.5, 5f64, 7.5,
                    10f64,
                ])
                .build(),
        }
    }
}
#[derive(Debug, Clone)]
pub struct SystemMetrics {
    pub users: UpDownCounter<u64>,
    pub buckets: UpDownCounter<u64>,
}

#[derive(Debug, Clone)]
pub struct BucketMetrics {
    pub number_of_objects: UpDownCounter<u64>,
    /// The size of the content ignored metadata, tags, etc.
    pub objects_content_size: Histogram<u64>,
    /// Total size of the bucket
    pub total_bucket_usage: Histogram<u64>,
    pub active_multi_part_uploads: UpDownCounter<u64>,
}
