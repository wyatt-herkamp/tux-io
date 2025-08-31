use tux_io_encoding::RawDateTime;

pub struct DirectoryFileHeader {
    pub version: u8,
    pub build_time: RawDateTime,
    pub number_of_entries: u64,
    pub start_of_entries: u64,
}
