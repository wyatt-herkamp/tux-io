use std::{error::Error, fmt::Debug, io::Write, sync::Arc};
pub mod hashing;
pub mod os;
#[cfg(test)]
pub mod test;
use tux_io_encoding::{MetadataMap, Tags};

use crate::os::FsStats;
mod object;
pub use object::*;
pub mod service_fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskUsageType {
    Content,
    FullFile,
}

pub trait ObjectStore {
    type Error: Error;
    type Object: ObjectType<Error = Self::Error>;
    type PutWriter<'a>: Write + 'a
    where
        Self: 'a;

    fn get(&self, key: &str) -> Result<Option<Self::Object>, Self::Error> {
        self.get_with_version(key, None)
    }

    fn get_with_version(
        &self,
        key: &str,
        version: Option<&str>,
    ) -> Result<Option<Self::Object>, Self::Error>;

    fn put<'a>(
        &'a self,
        key: &str,
        metadata: MetadataMap,
        tags: Tags,
    ) -> Result<Self::PutWriter<'a>, Self::Error> {
        self.put_with_version(key, None, metadata, tags)
    }

    fn put_with_version<'a>(
        &'a self,
        key: &str,
        version: Option<&str>,
        metadata: MetadataMap,
        tags: Tags,
    ) -> Result<Self::PutWriter<'a>, Self::Error>;

    /// Returns True if the object exists. Otherwise, returns False. Err for any other error
    fn delete(&self, key: &str) -> Result<bool, Self::Error> {
        self.delete_with_version(key, None)
    }

    fn delete_with_version(&self, key: &str, version: Option<&str>) -> Result<bool, Self::Error>;

    fn list(
        &self,
        path: Option<&str>,
        delimiter: Option<&str>,
    ) -> Result<Vec<Self::Object>, Self::Error>;

    fn disk_usage(&self) -> Result<FsStats, Self::Error>;

    fn disk_usage_in_key(&self, key: &str, usage_type: DiskUsageType)
    -> Result<usize, Self::Error>;
}
pub trait AsyncObjectStore: ObjectStore {}
impl<T: ObjectStore> ObjectStore for Arc<T> {
    type Error = T::Error;
    type Object = T::Object;
    type PutWriter<'a>
        = T::PutWriter<'a>
    where
        Self: 'a;

    fn get(&self, key: &str) -> Result<Option<Self::Object>, Self::Error> {
        T::get(self, key)
    }

    fn get_with_version(
        &self,
        key: &str,
        version: Option<&str>,
    ) -> Result<Option<Self::Object>, Self::Error> {
        T::get_with_version(self, key, version)
    }

    fn put<'a>(
        &'a self,
        key: &str,
        metadata: MetadataMap,
        tags: Tags,
    ) -> Result<Self::PutWriter<'a>, Self::Error> {
        T::put(self, key, metadata, tags)
    }
    fn put_with_version<'a>(
        &'a self,
        key: &str,
        version: Option<&str>,
        metadata: MetadataMap,
        tags: Tags,
    ) -> Result<Self::PutWriter<'a>, Self::Error> {
        T::put_with_version(self, key, version, metadata, tags)
    }
    fn delete(&self, key: &str) -> Result<bool, Self::Error> {
        T::delete(self, key)
    }

    fn delete_with_version(&self, key: &str, version: Option<&str>) -> Result<bool, Self::Error> {
        T::delete_with_version(self, key, version)
    }

    fn list(
        &self,
        path: Option<&str>,
        delimiter: Option<&str>,
    ) -> Result<Vec<Self::Object>, Self::Error> {
        T::list(self, path, delimiter)
    }

    fn disk_usage(&self) -> Result<FsStats, Self::Error> {
        T::disk_usage(self)
    }

    fn disk_usage_in_key(
        &self,
        key: &str,
        usage_type: DiskUsageType,
    ) -> Result<usize, Self::Error> {
        T::disk_usage_in_key(self, key, usage_type)
    }
}

impl<T: AsyncObjectStore> AsyncObjectStore for T {}
