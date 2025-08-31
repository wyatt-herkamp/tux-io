mod header;

use crate::service_fs::path::ObjectPath;

pub struct DirectoryFile {
    pub files: Vec<ObjectPath>,
    pub common_prefix: Vec<ObjectPath>,
}
