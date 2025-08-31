use std::{ffi::CString, io::Error, mem, os::unix::ffi::OsStrExt, path::Path};

use crate::os::{FsStats, OsErr};

pub fn statvfs(path: &Path) -> Result<FsStats, OsErr> {
    let cstr = match CString::new(path.as_os_str().as_bytes()) {
        Ok(cstr) => cstr,
        Err(err) => return Err(OsErr::InvalidCStringPath(err)),
    };

    unsafe {
        let mut stat: libc::statvfs = mem::zeroed();
        // danburkert/fs2-rs#1: cast is necessary for platforms where c_char != u8.
        if libc::statvfs(cstr.as_ptr() as *const _, &mut stat) != 0 {
            Err(OsErr::IoError(Error::last_os_error()))
        } else {
            Ok(FsStats {
                free_space: stat.f_frsize as u64 * stat.f_bfree as u64,
                available_space: stat.f_frsize as u64 * stat.f_bavail as u64,
                total_space: stat.f_frsize as u64 * stat.f_blocks as u64,
                allocation_granularity: stat.f_frsize as u64,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::os::unix::statvfs;
    #[test]
    fn test_statvfs() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let result: Result<crate::os::FsStats, crate::os::OsErr> = statvfs(&path);
        assert!(result.is_ok());

        let stats = result.unwrap();
        assert!(stats.free_space > 0);
        assert!(stats.available_space > 0);
        assert!(stats.total_space > 0);
        assert!(stats.allocation_granularity > 0);
        println!("Stats: {:?}", stats);

        println!(
            "Free Space: {}",
            humansize::format_size(stats.free_space, humansize::DECIMAL)
        );
        println!(
            "Available Space: {}",
            humansize::format_size(stats.available_space, humansize::DECIMAL)
        );
        println!(
            "Total Space: {}",
            humansize::format_size(stats.total_space, humansize::DECIMAL)
        );
        println!(
            "Allocation Granularity: {}",
            humansize::format_size(stats.allocation_granularity, humansize::DECIMAL)
        );
    }
}
