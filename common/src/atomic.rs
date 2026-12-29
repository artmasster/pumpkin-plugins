//! Shared by the native generator, WASM plugins and their standalone stores.
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// The temporary file belongs to this write. Leave a pre-existing .tmp or a
/// concurrent writer alone, even for two files that only differ by extension.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    for i in 0..32 {
        let mut tmp = path.as_os_str().to_owned();
        tmp.push(format!(".part-{i}"));
        let mut out = match fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = out.write_all(bytes);
        drop(out);
        let result = result.and_then(|()| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        return result;
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "no free temporary file"))
}
