use std::{
    fs::OpenOptions, path::{Path, PathBuf}, sync::Arc
};
mod path;
use http::header::{ETAG, LAST_MODIFIED};
use tokio::sync::Notify;
use tracing::{error, instrument, trace};
use tux_io_encoding::{MetadataMap, RawDateTime, Tags};

use crate::{
    DiskUsageType, ObjectStore,
    hashing::{ObjectHasherFactory, Sha2256Factory},
    os::{FsStats, OsErr},
    service_fs::{
        files::directory::DirectoryFile, metadata::{CREATED_AT, ETAG_PROVIDER}, object::{FsObject, io::PutFileWriter}, path::{InvalidPath, ObjectPath, PathSegment}, processor::{FSObjectProcessor, FsEvent}
    },
};
pub mod files;
pub mod metadata;
pub mod object;
pub mod processor;
pub mod utils;
#[derive(Debug, thiserror::Error)]
pub enum FSObjectStoreError {
    #[error(transparent)]
    IO(#[from] std::io::Error),
    #[error(transparent)]
    Encoding(#[from] tux_io_encoding::EncodingError),
    #[error("Action not supported: {0}")]
    UnsupportedAction(&'static str),
    #[error("Expected a directory but found a file")]
    ExpectedDirectory,
    #[error("Invalid store name:")]
    InvalidStoreName,
    #[error(transparent)]
    OsError(#[from] OsErr),
    #[error(transparent)]
    TokioJoinError(#[from] tokio::task::JoinError),
    #[error(transparent)]
    ObjectPathError(#[from] InvalidPath),
    #[error("Versioning is Disabled")]
    VersioningDisabled,
    #[error(transparent)]
    DirectoryFileError(#[from] files::directory::DirectoryFileError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ETagProvider {
    SHA256,
    SHA512,
}
impl ETagProvider {}
#[derive(Debug, Clone)]
pub struct FSObjectStoreSettings {
    pub e_tag_provider: ETagProvider,
    pub max_object_size: Option<u64>,
}
pub struct FSObjectStore {
    pub root_path: PathBuf,
    pub hash_factory: Sha2256Factory,
    pub fs_event_sender: Option<flume::Sender<FsEvent>>,
    pub notify: Arc<Notify>,
    pub task: tokio::task::JoinHandle<()>,
}
impl FSObjectStore {
    pub fn new(root_path: PathBuf) -> Result<Self, FSObjectStoreError> {
        let shutdown_notify = Arc::new(Notify::new());
        let (fs_event_sender, fs_event_receiver) = flume::unbounded();
        let hash_factory = Sha2256Factory::default();
        let fs_path_processor = FSObjectProcessor {
            events: fs_event_receiver,
            base_path: root_path.clone(),
            notify: shutdown_notify.clone(),
        };
        let task = tokio::spawn(async move {
            fs_path_processor.run().await;
        });
        let store = FSObjectStore {
            root_path,
            hash_factory,
            fs_event_sender: Some(fs_event_sender),
            notify: shutdown_notify,
            task,
        };
        Ok(store)
    }
    pub async fn shutdown(mut self) -> Result<(), FSObjectStoreError> {
        let sender = self.fs_event_sender.take();
        drop(sender);
        self.notify.notify_waiters();
        self.task.await.unwrap();
        Ok(())
    }
    fn send_event(&self, event: FsEvent) -> Result<(), FSObjectStoreError> {
        if let Some(sender) = &self.fs_event_sender {
            sender.send(event).map_err(|_| {
                FSObjectStoreError::IO(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    "Failed to send FS event",
                ))
            })?;
        }
        Ok(())
    }
}
impl ObjectStore for FSObjectStore {
    type Error = FSObjectStoreError;
    type Object = FsObject;
    type PutWriter<'a>
        = PutFileWriter<'a>
    where
        Self: 'a;

    fn get(&self, key: &str) -> Result<Option<FsObject>, Self::Error> {
        self.get_with_version(key, None)
    }
    fn get_with_version(
        &self,
        key: &str,
        version: Option<&str>,
    ) -> Result<Option<FsObject>, Self::Error> {
        let path = self.make_path(key, version)?;
        if !path.exists() {
            return Ok(None);
        }
        let object = FsObject::open(path)?;
        Ok(Some(object))
    }
    fn put<'a>(
        &'a self,
        key: &str,
        metadata: MetadataMap,
        tags: Tags,
    ) -> Result<Self::PutWriter<'a>, Self::Error> {
        self.put_with_version(key, None, metadata, tags)
    }
    #[instrument(skip(self))]
    fn put_with_version<'a>(
        &'a self,
        key: &str,
        version: Option<&str>,
        mut metadata: MetadataMap,
        tags: Tags,
    ) -> Result<Self::PutWriter<'a>, Self::Error> {
        let (directory, object_sys_path, object_path) = self.put_path(key, version)?;
        let now = RawDateTime::now_chrono_local();
        let created_at = self.get_current_created_at(&object_sys_path).unwrap_or(now);
        metadata.insert(CREATED_AT.into(), created_at.into());
        metadata.insert(LAST_MODIFIED.into(), now.into());
        metadata.insert(
            ETAG_PROVIDER.into(),
            self.hash_factory.name().to_owned().into(),
        );
        let etag_empty = vec![0u8; self.hash_factory.output_size()];
        metadata.insert(ETAG.into(), etag_empty.into());
        trace!(?metadata, "Putting object with metadata");
        let (object, file) = FsObject::initiate(object_sys_path, metadata, tags)?;
        let hasher = self.hash_factory.create_hasher();
        let writer = PutFileWriter::new(self, object, hasher, file)?;
        self.send_event(FsEvent::NewFile {
            path: object_path,
            directory_path: directory,
        })?;
        Ok(writer)
    }
    fn delete(&self, key: &str) -> Result<bool, Self::Error> {
        self.delete_with_version(key, None)
    }
    fn delete_with_version(&self, key: &str, version: Option<&str>) -> Result<bool, Self::Error> {
        let path = self.make_path(key, version)?;
        match std::fs::remove_file(path) {
            Ok(_) => Ok(true),
            Err(err) => {
                if err.kind() == std::io::ErrorKind::NotFound {
                    Ok(false)
                } else {
                    Err(FSObjectStoreError::IO(err))
                }
            }
        }
    }
    fn list(
        &self,
        path: Option<&str>,
        delimiter: Option<&str>,
    ) -> Result<Vec<Self::Object>, Self::Error> {
        let (path, object_path) = path
            .map(|p| self.make_list_path(p))
            .transpose()?
            .unwrap_or_else(|| (self.root_path.clone(), ObjectPath::default()));

        let directory_file_path = path.join("directory.tuxio");
        if !directory_file_path.exists() {
            error!(?directory_file_path, "Directory File Not Found");
            return Ok(vec![]);
        }

        let mut file = OpenOptions::new().read(true).open(&directory_file_path)?;
        let directory_file = DirectoryFile::read_from_reader(&mut file)?;

        // TODO: Implement `delimiter`
        trace!(?path, ?object_path, "Listing objects");
        let mut objects = Vec::new();
        for entry in directory_file.files {
            let path = self.path_from_object_path(&entry);
            if !path.exists(){
                error!(?path, "Object listed in directory file but does not exist");
                continue;
            }
            if !entry.starts_with(&object_path) {
                trace!(?entry,?object_path, "Skipping object as it is outside the requested path");
                continue;
            }
            let object = FsObject::open(&path)?;
            objects.push(object);
        }
        Ok(objects)
    }

    fn disk_usage(&self) -> Result<FsStats, Self::Error> {
        let stats = crate::os::fs_stats_for_path(&self.root_path)?;
        Ok(stats)
    }

    fn disk_usage_in_key(
        &self,
        key: &str,
        usage_type: DiskUsageType,
    ) -> Result<usize, Self::Error> {
        todo!()
    }
}
impl FSObjectStore {
    fn list_add_all(
        &self,
        path: &Path,
        result: &mut Vec<FsObject>,
    ) -> Result<(), FSObjectStoreError> {
        let object_path = path.join("object.tuxio");
        if object_path.exists() {
            let object = FsObject::open(object_path)?;
            result.push(object);
        }
        let read_dir = std::fs::read_dir(&path)?;
        for entry in read_dir {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                self.list_add_all(&entry.path(), result)?;
            }
        }
        Ok(())
    }
    /// Tries to get the current created_at timestamp of the object at the given path.
    /// Will ignore all errors.
    fn get_current_created_at(&self, path: &Path) -> Option<RawDateTime> {
        if !path.exists() {
            return None;
        }
        let existing = match FsObject::open(path) {
            Ok(existing) => existing,
            Err(err) => {
                error!(?err, "Failed to get existing object");
                return None;
            }
        };
        existing
            .metadata
            .get(&CREATED_AT.into())
            .cloned()
            .and_then(|v| v.into())
    }
    fn put_path(
        &self,
        key: &str,
        version: Option<&str>,
    ) -> Result<(PathBuf, PathBuf, ObjectPath), FSObjectStoreError> {
        let path = ObjectPath::try_from(key)?;
        let directory_path = self.root_path.join(key);
        let directory_path = if directory_path.exists() {
            if directory_path.is_file() {
                return Err(FSObjectStoreError::ExpectedDirectory);
            } else {
                directory_path
            }
        } else {
            std::fs::create_dir_all(&directory_path)?;
            directory_path
        };

        let file_path = if let Some(version) = version {
            directory_path.join(format!("object-{}.tuxio", version))
        } else {
            directory_path.join("object.tuxio")
        };
        Ok((directory_path, file_path, path))
    }
    fn path_from_object_path(&self, path: &ObjectPath) -> PathBuf {
        self.root_path.join(path.to_string()).join("object.tuxio")
    }

    fn make_path(&self, key: &str, version: Option<&str>) -> Result<PathBuf, FSObjectStoreError> {
        let path = self.root_path.join(key);
        let path = if path.exists() {
            if path.is_file() {
                return Err(FSObjectStoreError::ExpectedDirectory);
            } else {
                path
            }
        } else {
            std::fs::create_dir_all(&path)?;
            path
        };

        if let Some(version) = version {
            Ok(path.join(format!("object-{}.tuxio", version)))
        } else {
            Ok(path.join("object.tuxio"))
        }
    }
    fn make_list_path(
        &self,
        key: &str,
    ) -> Result<(PathBuf, ObjectPath), FSObjectStoreError> {
        let mut base_path = self.root_path.clone();
        let path = ObjectPath::try_from(key)?;
        let mut path_iterator = path.iter().peekable();
        while let Some(part) = path_iterator.next() {
            if path_iterator.peek().is_none() && !path.ends_with_slash() {
                break;
            }
            base_path = base_path.join(part);
        }
        Ok((base_path, path))
    }
}
#[cfg(test)]
mod tests {
    use anyhow::Context;
    use console::Style;
    use http::header::CONTENT_TYPE;
    use pretty_assertions::assert_eq;

    use std::io::{Read, Write};

    use rand::Rng;

    use crate::{
        ObjectType,
        test::{get_test_fs_object_store_path, init_logger},
    };

    use super::*;

    fn random_key() -> String {
        let mut rand = rand::rng();
        let mut base = "rand_tests/".to_string();
        let num_of_parts = rand.random_range(1..5);
        for _ in 0..num_of_parts {
            let part_len = rand.random_range(3..10);
            let part: String = (0..part_len)
                .map(|_| rand.random_range(b'a'..=b'z') as char)
                .collect();
            base.push_str(&part);
            base.push('/');
        }
        base.pop();
        base.to_owned()
    }
    fn create_test_object_at(
        store: &FSObjectStore,
        path: &str,
        tags: &Tags,
    ) -> anyhow::Result<Vec<u8>> {
        let mut writer = store.put(path, Tags::new(), tags.clone())?;
        let mut rand = rand::rng();
        // Write 1024 random bytes
        let random_bytes: Vec<u8> = (0..1024).map(|_| rand.random_range(0..=255)).collect();
        writer.write_all(&random_bytes)?;
        writer.close_writer()?;
        Ok(random_bytes)
    }
    fn create_test_object(store: &FSObjectStore, tags: Tags) -> anyhow::Result<(String, Vec<u8>)> {
        let key = random_key();
        create_test_object_at(store, &key, &tags).map(|content| (key, content))
    }
    #[tokio::test]
    async fn test_fs_put() -> anyhow::Result<()> {
        init_logger();
        let store = FSObjectStore::new(get_test_fs_object_store_path())?;
        {
            let key = "test_object";
            let mut metadata = MetadataMap::new();
            metadata.insert(CONTENT_TYPE.into(), "text/plain".to_owned().into());
            let mut tags = Tags::new();
            tags.insert("tag".to_owned(), "value".to_owned().into());

            let mut writer = store.put(key, metadata, tags).unwrap();

            writer.write_all(b"Hello, world!").unwrap();

            writer.close_writer().unwrap();

            let mut object = store.get(key).unwrap().unwrap();

            println!("Header: {:#?}", object.header);
            let key_style = Style::new().underlined().green();
            for (key, value) in object.metadata.0.iter() {
                println!("Metadata: {} = {:?}", key_style.apply_to(key), value);
            }
            let tags = object.read_tags()?;
            println!("Tags: {:#?}", tags);
            assert_eq!(tags.get("tag"), Some(&"value".to_owned().into()));
            let mut read = object.content_reader()?;

            let mut content = String::new();
            read.read_to_string(&mut content)?;
            println!("Content: {:?}", content);
            assert_eq!(content, "Hello, world!");
        }
        store.shutdown().await?;
        Ok(())
    }
    #[tokio::test]
    async fn test_update_tags() -> anyhow::Result<()> {
        init_logger();
        let store = FSObjectStore::new(get_test_fs_object_store_path())?;

        let (key, content) = create_test_object(&store, Tags::new())?;
        let mut object = store.get(&key)?.context("Failed to get object")?;
        println!("{:#?}", object);
        for i in 0..5 {
            let mut tags = object.read_tags()?;
            tags.insert(format!("tag{}", i), format!("value{}", i).into());
            object.write_tags(tags)?;
        }
        let mut object = store.get(&key)?.context("Failed to get object")?;
        let tags = object.read_tags()?;
        for i in 0..5 {
            assert_eq!(
                tags.get(&format!("tag{}", i)),
                Some(&format!("value{}", i).into())
            );
        }
        let mut read = object.content_reader()?;
        let mut read_content = Vec::new();
        read.read_to_end(&mut read_content)?;
        assert_eq!(read_content.len(), content.len());
        if read_content != content {
            panic!("Content did not survive round-trip");
        }
        Ok(())
    }

    #[tokio::test]
    async fn delete_tags() -> anyhow::Result<()> {
        init_logger();
        let store = FSObjectStore::new(get_test_fs_object_store_path())?;

        let mut tags = Tags::new();
        for i in 0..5 {
            tags.insert(format!("tag{}", i), format!("value{}", i).into());
        }
        let (key, content) = create_test_object(&store, tags)?;
        let mut object = store.get(&key)?.unwrap();
        let tags = object.read_tags()?;
        for i in 0..5 {
            assert_eq!(
                tags.get(&format!("tag{}", i)),
                Some(&format!("value{}", i).into())
            );
        }
        object.write_tags(Tags::new())?;
        assert_eq!(object.tag_count()?, 0);
        let mut read = object.content_reader()?;
        let mut read_content = Vec::new();
        read.read_to_end(&mut read_content)?;
        assert_eq!(read_content.len(), content.len());
        assert_eq!(read_content, content, "Content did not survive round-trip");
        Ok(())
    }

    #[tokio::test]
    async fn list_test() -> anyhow::Result<()> {
        init_logger();

        let paths = vec!["list/test-1", "list/test-1/test", "list/test-1/test/test"];
        let store = FSObjectStore::new(get_test_fs_object_store_path())?;

        for path in &paths {
            create_test_object_at(&store, path, &Tags::new())?;
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let result = store.list(Some("list/test-1/"), None)?;
        for path in result {
            println!("Found path: {}", path.key.display());
        }
        println!("--- Listing without trailing slash ---");
        let result = store.list(Some("list/test-1"), None)?;
        for path in result {
            println!("Found path: {}", path.key.display());
        }
        store.shutdown().await?;
        Ok(())
    }
}
