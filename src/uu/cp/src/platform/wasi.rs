// This file is part of the uutils coreutils package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

// spell-checker:ignore filetime utimensat

use std::io::{Error, Result};
use std::path::Path;

use filetime::FileTime;
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};

/// WASI replacement for `filetime::set_file_times`, which is an unimplemented
/// stub there.
pub(crate) fn set_file_times(path: &Path, atime: FileTime, mtime: FileTime) -> Result<()> {
    set_times(path, atime, mtime, AtFlags::empty())
}

/// WASI replacement for `filetime::set_symlink_file_times`.
pub(crate) fn set_symlink_file_times(path: &Path, atime: FileTime, mtime: FileTime) -> Result<()> {
    set_times(path, atime, mtime, AtFlags::SYMLINK_NOFOLLOW)
}

fn set_times(path: &Path, atime: FileTime, mtime: FileTime, flags: AtFlags) -> Result<()> {
    let timestamps = Timestamps {
        last_access: Timespec {
            tv_sec: atime.unix_seconds(),
            tv_nsec: atime.nanoseconds() as _,
        },
        last_modification: Timespec {
            tv_sec: mtime.unix_seconds(),
            tv_nsec: mtime.nanoseconds() as _,
        },
    };
    utimensat(CWD, path, &timestamps, flags).map_err(Error::from)
}
