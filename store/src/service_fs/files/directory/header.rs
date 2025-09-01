use tux_io_encoding::{
    EncodingError, MAGIC_VALUE, ReadableObjectType, TuxIOType, WritableObjectType,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryFileHeader {
    pub version: u8,
}
impl Default for DirectoryFileHeader {
    fn default() -> Self {
        Self { version: 0 }
    }
}
impl TuxIOType for DirectoryFileHeader {
    fn size(&self) -> usize {
        4
    }
}
impl ReadableObjectType for DirectoryFileHeader {
    fn read_size<R: std::io::Read + std::io::Seek>(
        _: &mut R,
    ) -> Result<usize, tux_io_encoding::EncodingError> {
        Ok(4)
    }

    fn read_from_reader<R: std::io::Read>(
        reader: &mut R,
    ) -> Result<Self, tux_io_encoding::EncodingError>
    where
        Self: Sized,
    {
        let magic: [u8; 3] = {
            let mut buf = [0u8; 3];
            reader.read_exact(&mut buf)?;
            buf
        };
        if magic != MAGIC_VALUE {
            return Err(EncodingError::InvalidMagic);
        }
        let version = u8::read_from_reader(reader)?;
        Ok(Self { version })
    }
}
impl WritableObjectType for DirectoryFileHeader {
    fn write_to_writer<W: std::io::Write>(&self, writer: &mut W) -> Result<(), EncodingError> {
        writer.write_all(&MAGIC_VALUE)?;
        self.version.write_to_writer(writer)?;
        Ok(())
    }
}
