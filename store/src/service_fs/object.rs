use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
mod async_io;
mod internal;
pub(crate) mod io;
use crate::{ObjectType, service_fs::FSObjectStoreError};
use opentelemetry::trace::Status;
use tracing::{instrument, trace, warn};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tux_io_encoding::{
    FileSections, MetadataMap, ObjectHeader, ReadableObjectType, SeekWithHeader, Tags,
    WritableObjectType,
};

#[derive(Debug, Clone, PartialEq)]
pub struct FsObject {
    pub header: ObjectHeader,
    pub key: PathBuf,
    pub metadata: MetadataMap,
}
impl Default for FsObject {
    fn default() -> Self {
        Self {
            header: ObjectHeader::default(),
            key: PathBuf::new(),
            metadata: MetadataMap::new(),
        }
    }
}
impl ObjectType for FsObject {
    type Error = FSObjectStoreError;
    type Reader<'a>
        = io::ObjectReader<'a>
    where
        Self: 'a;
    type Writer<'a>
        = io::ObjectWriter<'a>
    where
        Self: 'a;
    fn key(&self) -> &str {
        self.key.to_str().unwrap_or_default()
    }

    fn size(&self) -> u64 {
        self.header.content_length
    }
    fn full_size(&self) -> Result<u64, Self::Error> {
        let metadata = File::open(&self.key)?.metadata()?;
        Ok(metadata.len())
    }
    fn content_reader(&mut self) -> Result<Self::Reader<'_>, Self::Error> {
        let reader = io::ObjectReader::new(self)?;
        Ok(reader)
    }
    fn content_writer(&mut self) -> Result<Self::Writer<'_>, Self::Error> {
        let writer = io::ObjectWriter::new(self)?;
        Ok(writer)
    }
    /// Might result in an IO Operation.
    fn tag_count(&self) -> Result<u16, Self::Error> {
        let mut file = std::fs::File::open(&self.key)?;
        file.seek(std::io::SeekFrom::Start(self.header.tags_start as u64))?;
        Ok(Tags::<String>::read_tag_count(&mut file)?)
    }
    #[instrument(skip(self))]
    fn write_tags(&mut self, tags: Tags) -> Result<(), Self::Error> {
        let mut file = self.open_file_for_update()?;
        let to_bytes = tags.write_to_bytes()?;
        let space_for_tags = self.header.tags_space();
        trace!(?space_for_tags, "Writing {} bytes of tags", to_bytes.len());
        if to_bytes.len() > space_for_tags {
            self.resize_tag_size(to_bytes.len(), &mut file)?;
        }
        file.seek_to_section_with_header(FileSections::Tags, &self.header)?;
        trace!("Writing tags at position {}", self.header.tags_start);

        file.write_all(&to_bytes)?;
        file.flush()?;
        file.sync_all()?;
        file.unlock()?;
        Ok(())
    }

    fn read_tags(&self) -> Result<Tags, Self::Error> {
        if self.header.tags_start == 0 {
            trace!("Object has no tags");
            return Ok(Tags::default());
        }
        let mut file = std::fs::File::open(&self.key)?;
        file.seek(std::io::SeekFrom::Start(self.header.tags_start as u64))?;
        Ok(Tags::read_from_reader(&mut file)?)
    }
}
impl FsObject {
    pub fn open(key: impl AsRef<Path>) -> Result<Self, FSObjectStoreError> {
        let key = key.as_ref().to_path_buf();
        let mut file = std::fs::File::open(&key)?;
        let header = ObjectHeader::read_from_reader(&mut file)?;
        let metadata = MetadataMap::read_from_reader(&mut file)?;
        Ok(FsObject {
            key,
            header,
            metadata,
        })
    }

    /// Initiates a new file object
    ///
    /// The header is initialized with default values. and the metadata and tags are written to the file.
    pub fn initiate(
        key: PathBuf,
        metadata: MetadataMap,
        tags: Tags,
    ) -> Result<(Self, File), FSObjectStoreError> {
        let mut header = ObjectHeader::default();
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .read(true)
            .open(&key)?;
        file.lock()?;
        header.write_to_writer(&mut file)?;
        metadata.write_to_writer(&mut file)?;
        let tags_start = file.stream_position()?;
        header.tags_start = tags_start as u16;
        tags.write_to_writer(&mut file)?;

        let content_start = file.stream_position()?;
        header.content_start = content_start as u32;
        Ok((
            FsObject {
                key,
                header,
                metadata,
            },
            file,
        ))
    }
    /// Opens a file and locks it.
    ///
    /// Don't forget to unlock the file after you're done with it.
    fn open_file_for_update(&self) -> Result<File, FSObjectStoreError> {
        let file = OpenOptions::new().read(true).write(true).open(&self.key)?;
        file.lock()?;
        Ok(file)
    }

    fn read_all_content_from_reader<R: Read + Seek>(
        &mut self,
        reader: &mut R,
    ) -> Result<Vec<u8>, FSObjectStoreError> {
        reader.seek(std::io::SeekFrom::Start(self.header.content_start as u64))?;
        let mut content = Vec::with_capacity(self.header.content_length as usize);
        reader.read_to_end(&mut content)?;
        Ok(content)
    }

    #[instrument(skip(self, file), fields(self.key, new_size))]
    fn resize_tag_size(
        &mut self,
        new_size_raw: usize,
        file: &mut File,
    ) -> Result<(), FSObjectStoreError> {
        let span = tracing::Span::current();
        let content = self.read_all_content_from_reader(file)?;
        assert_eq!(
            content.len(),
            self.header.content_length as usize,
            "Content length mismatch"
        );
        trace!("Read {} bytes of content", content.len());
        // TODO: Content Should be backed up. Just in case.
        if new_size_raw < self.header.tags_space() {
            return Err(FSObjectStoreError::UnsupportedAction(
                "Tag size reduction is not supported",
            ));
        }
        let new_size = tag_size_math(new_size_raw, 32);
        span.record("new_size", new_size);
        let space_to_add = new_size - self.header.tags_space();
        trace!(
            "Writing {} bytes of zeros to increase tag size",
            space_to_add
        );

        file.seek(std::io::SeekFrom::Start(self.header.content_start as u64))?;
        // Write zeros to increase the size of the tags
        let zeros = vec![0u8; space_to_add];
        file.write_all(&zeros)?;
        // Update the header
        self.header.content_start += space_to_add as u32;
        // Write the content back
        file.write_all(&content)?;
        trace!(
            "New Content Starting Position: {}",
            self.header.content_start
        );
        file.seek(SeekFrom::Start(0))?;
        self.write_header(file)?;
        // TODO: Validate the file integrity

        span.set_status(Status::Ok);

        Ok(())
    }
    fn write_header(&mut self, writer: &mut impl Write) -> Result<(), FSObjectStoreError> {
        self.header.write_to_writer(writer)?;
        Ok(())
    }
}

fn tag_size_math(size: usize, tag_boundry_size: usize) -> usize {
    assert_eq!(
        tag_boundry_size % 8,
        0,
        "Tag boundary size must be a multiple of 8"
    );
    if (size % tag_boundry_size) == 0 {
        return size + tag_boundry_size;
    }
    size + (tag_boundry_size - (size % tag_boundry_size)) % tag_boundry_size
}

#[cfg(test)]
mod tests {
    use crate::service_fs::object::tag_size_math;

    #[test]
    fn test_tag_size_math() {
        assert_eq!(tag_size_math(0, 8), 8);
        assert_eq!(tag_size_math(8, 8), 16);
        assert_eq!(tag_size_math(9, 8), 16);
        assert_eq!(tag_size_math(15, 8), 16);
        assert_eq!(tag_size_math(16, 8), 24);
        assert_eq!(tag_size_math(24, 8), 32);
        assert_eq!(tag_size_math(32, 8), 40);
        assert_eq!(tag_size_math(40, 8), 48);
    }
}
