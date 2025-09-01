use std::{
    fs::File,
    io::{Seek, Write},
};

use tracing::{event, warn};
use tux_io_encoding::{ValueType, WritableObjectType};

use crate::{
    hashing::{ObjectHasher, Sha2256Hasher},
    service_fs::{FSObjectStore, FSObjectStoreError, object::FsObject},
};
enum State<H: ObjectHasher> {
    Writing { hash_provider: H, file: File },
    Finished,
}
#[allow(unused)]
pub struct PutFileWriter<'store> {
    store: &'store FSObjectStore,
    object_store: FsObject,
    bytes_written: u64,
    state: State<Sha2256Hasher>,
}
impl<'store> PutFileWriter<'store> {
    pub fn new(
        store: &'store FSObjectStore,
        object_store: FsObject,
        hash_provider: Sha2256Hasher,
        file: File,
    ) -> Result<Self, FSObjectStoreError> {
        let this = Self {
            store,
            object_store,
            state: State::Writing {
                hash_provider,
                file,
            },
            bytes_written: 0,
        };
        Ok(this)
    }
    fn file_mut(&mut self) -> Result<&mut File, std::io::Error> {
        match &mut self.state {
            State::Writing { file, .. } => Ok(file),
            State::Finished => Err(std::io::Error::other("File is already closed")),
        }
    }
    fn writing_state_mut(&mut self) -> Result<(&mut Sha2256Hasher, &mut File), std::io::Error> {
        match &mut self.state {
            State::Writing {
                hash_provider,
                file,
            } => Ok((hash_provider, file)),
            State::Finished => Err(std::io::Error::other("File is already closed")),
        }
    }
    pub fn close_writer(&mut self) -> Result<(), FSObjectStoreError> {
        let State::Writing {
            hash_provider,
            mut file,
        } = std::mem::replace(&mut self.state, State::Finished)
        else {
            // File is already closed
            return Ok(());
        };
        file.sync_all()?;
        tracing::debug!(
            "Closed PutFileWriter with {} bytes written",
            self.bytes_written
        );

        self.object_store.header.content_length = self.bytes_written;
        match self
            .object_store
            .metadata
            .get_mut(&http::header::ETAG.into())
        {
            Some(ValueType::Bytes(etag_bytes)) => {
                hash_provider.finish_into(etag_bytes);
            }
            _ => {
                warn!("ETAG not found. This might be a problem.");
                // TODO: ensure metadata does't need to resized
                self.object_store.metadata.insert(
                    http::header::ETAG.into(),
                    vec![0u8; hash_provider.output_size()].into(),
                );
            }
        }

        file.seek(std::io::SeekFrom::Start(0))?;

        self.object_store.header.write_to_writer(&mut file)?;
        self.object_store.metadata.write_to_writer(&mut file)?;
        file.sync_all()?;
        file.unlock()?;
        tracing::debug!("Successfully finalized PutFileWriter");
        Ok(())
    }
}
impl<'store> Write for PutFileWriter<'store> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let (hasher, file) = self.writing_state_mut()?;
        let bytes = file.write(buf)?;
        hasher.update_hash(buf[0..bytes].as_ref());
        self.bytes_written += bytes as u64;
        Ok(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file_mut()?.flush()
    }
}
impl Drop for PutFileWriter<'_> {
    fn drop(&mut self) {
        if let Err(err) = self.close_writer() {
            event!(tracing::Level::ERROR, error = %err, "Failed to close PutFileWriter");
        }
    }
}
