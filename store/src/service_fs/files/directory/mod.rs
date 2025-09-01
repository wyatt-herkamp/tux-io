mod header;

use std::{
    collections::HashSet,
    fmt::Debug,
    fs::OpenOptions,
    io::{Seek, SeekFrom},
    path::Path,
};

use thiserror::Error;
use tracing::{instrument, trace, debug};
use tux_io_encoding::{ReadableObjectType, TuxIOType, WritableObjectType};

use crate::service_fs::{files::directory::header::DirectoryFileHeader, path::ObjectPath};
#[derive(Debug, Error)]
pub enum DirectoryFileError {
    #[error(transparent)]
    IOError(#[from] std::io::Error),
    #[error(transparent)]
    EncodingError(#[from] tux_io_encoding::EncodingError),
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DirectoryFile {
    pub header: DirectoryFileHeader,
    pub files: HashSet<ObjectPath>,
}
impl DirectoryFile {
    pub fn new(header: DirectoryFileHeader) -> Self {
        Self {
            header,
            files: HashSet::new(),
        }
    }
    pub fn add_file(&mut self, path: ObjectPath) {
        self.files.insert(path);
    }
    pub fn write_to_writer<W: std::io::Write>(
        &self,
        writer: &mut W,
    ) -> Result<(), DirectoryFileError> {
        self.header.write_to_writer(writer)?;
        self.files.write_to_writer(writer)?;
        Ok(())
    }
    pub fn read_from_reader<R: std::io::Read + std::io::Seek>(
        reader: &mut R,
    ) -> Result<Self, DirectoryFileError> {
        let header = DirectoryFileHeader::read_from_reader(reader)?;
        let files = HashSet::<ObjectPath>::read_from_reader(reader)?;
        Ok(Self { header, files })
    }
}
#[instrument]
pub fn add_object(
    path: ObjectPath,
    directory_path: impl AsRef<Path> + Debug,
) -> Result<(), DirectoryFileError> {
    let directory_path = directory_path.as_ref().join("directory.tuxio");
    if !directory_path.exists() {
        debug!(?directory_path, "Creating new directory file");
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .open(&directory_path)?;
        let mut header = DirectoryFile::default();
        header.add_file(path);
        header.write_to_writer(&mut file)?;
        return Ok(());
    }
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&directory_path)?;
    let header = DirectoryFileHeader::read_from_reader(&mut file)?;
    let number_of_files = u16::read_from_reader(&mut file)?;
    for entry in 0..number_of_files {
        // TODO: Check Sizes if they dont match the paths don't match
        let existing_path = ObjectPath::read_from_reader(&mut file)?;
        if existing_path == path {
            trace!(?path, "Path Already Exists at {entry}");
            return Ok(());
        }
    }
    trace!(?path, "Adding path to directory file. Seeking til end");
    file.seek(std::io::SeekFrom::End(0))?;
    path.write_to_writer(&mut file)?;
    trace!(?path, "Wrote new path to directory file");

    file.seek(SeekFrom::Start(header.size() as u64))?;
    (number_of_files + 1).write_to_writer(&mut file)?;

    Ok(())
}
