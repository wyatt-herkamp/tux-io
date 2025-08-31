use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, Write},
};
mod put;
use opentelemetry::trace::Status;
pub use put::PutFileWriter;
use tracing::{Span, debug};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::service_fs::{FSObjectStoreError, object::FsObject};

pub struct ObjectReader<'object> {
    #[allow(dead_code)]
    object: &'object mut FsObject,
    file: File,
}
impl<'object> ObjectReader<'object> {
    pub fn new(object: &'object mut FsObject) -> Result<Self, FSObjectStoreError> {
        let mut file = File::open(&object.key)?;
        file.seek(std::io::SeekFrom::Start(object.header.content_start as u64))?;
        debug!(
            content_start = object.header.content_start,
            "Seeked to content start"
        );
        let result = ObjectReader { object, file };
        Ok(result)
    }
}
impl Read for ObjectReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.file.read(buf)
    }
    fn read_vectored(&mut self, bufs: &mut [std::io::IoSliceMut<'_>]) -> std::io::Result<usize> {
        self.file.read_vectored(bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> std::io::Result<usize> {
        buf.reserve_exact(self.object.header.content_length as usize);
        self.file.read_to_end(buf)
    }
    fn read_to_string(&mut self, buf: &mut String) -> std::io::Result<usize> {
        self.file.read_to_string(buf)
    }
    fn read_exact(&mut self, buf: &mut [u8]) -> std::io::Result<()> {
        self.file.read_exact(buf)
    }
}

pub struct ObjectWriter<'object> {
    object: &'object mut FsObject,
    file: File,
    bytes_written: u64,
}

impl Drop for ObjectWriter<'_> {
    fn drop(&mut self) {
        // If the writer is dropped without closing, we should not leave the file in an inconsistent state
        // This is a safety measure to ensure that the file is not left open
        if let Err(err) = self.save() {
            Span::current().set_status(Status::error(err.to_string()));
            tracing::error!(
                error = %err,
                file = %self.object.key.display(),
                "Failed to close ObjectWriter"
            );
        }
    }
}
impl<'object> ObjectWriter<'object> {
    pub(super) fn new(object: &'object mut FsObject) -> Result<Self, FSObjectStoreError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .truncate(false)
            .open(&object.key)?;
        file.seek(std::io::SeekFrom::Start(object.header.content_start as u64))?;
        let result = ObjectWriter {
            object,
            file,
            bytes_written: 0,
        };
        Ok(result)
    }
    /// Saves the current state of the object writer.
    /// This method flushes the file and updates the content length in the object header.
    pub fn save(&mut self) -> Result<(), FSObjectStoreError> {
        self.file.flush()?;
        let old_content_length = self.object.header.content_length;
        self.object.header.content_length = self.bytes_written;
        if self.bytes_written < old_content_length {
            // If the new content length is less than the old one, truncate the file
            self.file.set_len(self.bytes_written)?;
        }
        self.bytes_written = 0; // Reset bytes_written after saving
        Ok(())
    }
}
impl std::io::Write for ObjectWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let bytes_written = self.file.write(buf)?;
        self.bytes_written += bytes_written as u64;
        Ok(bytes_written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
    fn write_vectored(&mut self, bufs: &[std::io::IoSlice<'_>]) -> std::io::Result<usize> {
        let bytes_written = self.file.write_vectored(bufs)?;
        self.bytes_written += bytes_written as u64;
        Ok(bytes_written)
    }
}

pub struct TagsReader<'object> {
    object: &'object mut FsObject,
    file: File,
    start: u64,
    end: u64,
    total_size: u64,
}
impl<'object> TagsReader<'object> {
    pub fn new(object: &'object mut FsObject) -> Result<Self, FSObjectStoreError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(false)
            .open(&object.key)?;
        let start = object.header.tags_start as u64;
        let end = object.header.content_start as u64;
        let total_size = end - start;
        file.seek(std::io::SeekFrom::Start(start))?;
        Ok(TagsReader {
            object,
            file,
            start,
            end,
            total_size,
        })
    }
}
impl<'object> TagsReader<'object> {
    fn is_position_in_range(&self, position: u64) -> bool {
        position >= self.start && position < self.end
    }
    fn space_left(&mut self) -> Result<u64, std::io::Error> {
        self.internal_cursor().map(|cursor| self.end - cursor)
    }
    fn internal_cursor(&mut self) -> Result<u64, std::io::Error> {
        self.file.stream_position().map(|pos| pos - self.start)
    }
}
impl Read for TagsReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let actual_cursor = self.file.stream_position()?;
        if actual_cursor >= self.end {
            // EOF
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Reached end of tags",
            ));
        }
        let space_left = self.space_left()? as usize;
        self.file.read(&mut buf[..space_left])
    }
}
impl Seek for TagsReader<'_> {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        let new_position = match pos {
            std::io::SeekFrom::Start(offset) => {
                if offset > self.end {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "Seek position out of range",
                    ));
                }
                if offset < self.start {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "Seek position out of range",
                    ));
                }
                std::io::SeekFrom::Start(self.start + offset)
            }
            std::io::SeekFrom::End(offset) => {
                if offset > 0 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "Seek position out of range",
                    ));
                }
                if offset < -(self.total_size as i64) {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "Seek position out of range",
                    ));
                }
                std::io::SeekFrom::End(self.total_size as i64 + offset)
            }
            std::io::SeekFrom::Current(offset) => {
                let new_position = self.internal_cursor()? as i64 + offset;
                if !self.is_position_in_range(new_position as u64) {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "Seek position out of range",
                    ));
                }
                std::io::SeekFrom::Current(new_position)
            }
        };
        self.file.seek(new_position).map(|pos| pos - self.start)
    }
    fn stream_position(&mut self) -> std::io::Result<u64> {
        self.internal_cursor()
    }
}
