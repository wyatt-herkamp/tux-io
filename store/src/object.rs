use std::{error::Error, io::Read, io::Write};

use tux_io_encoding::Tags;

pub trait ObjectType {
    type Error: Error;
    type Reader<'a>: Read + 'a
    where
        Self: 'a;
    type Writer<'a>: Write + 'a
    where
        Self: 'a;

    fn key(&self) -> &str;
    /// Returns the size of the object in bytes
    fn size(&self) -> u64;
    /// Returns the full size of the object including headers, tags, and content
    fn full_size(&self) -> Result<u64, Self::Error>;
    fn tag_count(&self) -> Result<u16, Self::Error>;
    fn write_tags(&mut self, tags: Tags) -> Result<(), Self::Error>;
    fn read_tags(&self) -> Result<Tags, Self::Error>;

    /// Opens a Reader to the object content
    fn content_reader(&mut self) -> Result<Self::Reader<'_>, Self::Error>;

    /// Opens a Writer to the object content
    fn content_writer(&mut self) -> Result<Self::Writer<'_>, Self::Error>;
}

pub trait ObjectTypeExt: ObjectType {
    fn read_content_to_end(&mut self) -> Result<Vec<u8>, Self::Error>
    where
        Self::Error: From<std::io::Error>,
    {
        let mut buffer = Vec::with_capacity(self.size() as usize);
        let mut reader = self.content_reader()?;
        reader.read_to_end(&mut buffer)?;
        Ok(buffer)
    }
}
