use std::{ffi::NulError, path::Path};

mod unix;
use cfg_if::cfg_if;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FsStats {
    pub free_space: u64,
    pub available_space: u64,
    pub total_space: u64,
    pub allocation_granularity: u64,
}
#[derive(thiserror::Error, Debug)]
pub enum OsErr {
    #[error("OS Error: {0}")]
    InvalidCStringPath(NulError),
    #[error("IO Error: {0}")]
    IoError(std::io::Error),
}

pub fn fs_stats_for_path(path: impl AsRef<Path>) -> Result<FsStats, OsErr> {
    let path = path.as_ref();
    cfg_if! {
        if #[cfg(unix)]{
            unix::statvfs(path)
        } else{
            unimplemented!("fs_stats_for_path is not implemented for this OS yet");
        }
    }
}
