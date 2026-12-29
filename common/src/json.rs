//! Distinguish a fresh installation from a damaged file without logging user data.
pub fn read<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> Result<Option<T>, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| format!("{name} (JSON, line {}, column {})", e.line(), e.column())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{name} ({e})")),
    }
}
