use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BucketConfig {
    pub max_size: u64,
    pub versioned: bool,

    pub bucket_path: Option<PathBuf>,
}
