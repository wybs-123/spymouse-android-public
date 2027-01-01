/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Anonymous, seekable files scoped to the application's temporary directory.
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) fn create(directory: &Path) -> io::Result<File> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    for _ in 0..128 {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(".touchhle-tmp-{}-{id}", std::process::id()));
        let mut options = OpenOptions::new();
        options.read(true).write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // FILE_FLAG_DELETE_ON_CLOSE: also cleans up on process termination.
            options.custom_flags(0x04000000).share_mode(0);
        }
        let file = match options.open(&path) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            result => result?,
        };
        #[cfg(unix)]
        std::fs::remove_file(&path)?;
        return Ok(file);
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "temporary filename retries exhausted"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Seek, SeekFrom, Write};

    #[test]
    fn independent_seekable_streams_and_cleanup() {
        let dir = std::env::temp_dir().join(format!("touchhle-tmp-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let mut a = create(&dir).unwrap();
        let mut b = create(&dir).unwrap();
        a.write_all(b"abc\0def").unwrap();
        b.write_all(b"other").unwrap();
        a.flush().unwrap();
        assert_eq!(a.seek(SeekFrom::End(0)).unwrap(), 7);
        a.seek(SeekFrom::Start(3)).unwrap();
        let mut result = Vec::new();
        a.read_to_end(&mut result).unwrap();
        assert_eq!(result, b"\0def");
        b.rewind().unwrap();
        result.clear();
        b.read_to_end(&mut result).unwrap();
        assert_eq!(result, b"other");
        a.set_len(2).unwrap();
        assert_eq!(a.metadata().unwrap().len(), 2);
        drop((a, b));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn missing_directory_returns_error() {
        let dir = std::env::temp_dir().join(format!("touchhle-absent-{}", std::process::id()));
        assert_eq!(create(&dir).unwrap_err().kind(), io::ErrorKind::NotFound);
    }
}
