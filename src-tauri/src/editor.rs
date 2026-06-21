use serde::Serialize;
use std::io::{self, ErrorKind};
use std::path::Path;

#[derive(Serialize, Clone)]
pub struct FileInfo {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified: String,
    pub created: String,
    pub is_dir: bool,
}

/// Read a file's contents as UTF-8 string.
pub fn read_file(path: &str) -> Result<String, io::Error> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(io::Error::new(ErrorKind::NotFound, "文件不存在"));
    }
    if p.is_dir() {
        return Err(io::Error::new(ErrorKind::InvalidInput, "路径是一个目录"));
    }
    std::fs::read_to_string(p)
}

/// Write content to a file (creates parent directories if needed).
pub fn write_file(path: &str, content: &str) -> Result<(), io::Error> {
    let p = Path::new(path);
    if let Some(parent) = p.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(p, content)
}

/// Get metadata about a file.
pub fn get_file_info(path: &str) -> Result<FileInfo, io::Error> {
    let p = Path::new(path);
    let metadata = p.metadata()?;

    use std::time::UNIX_EPOCH;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|t| {
            t.duration_since(UNIX_EPOCH)
                .ok()
                .map(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0))
        })
        .flatten()
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| "未知".into());

    let created = metadata
        .created()
        .ok()
        .and_then(|t| {
            t.duration_since(UNIX_EPOCH)
                .ok()
                .map(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0))
        })
        .flatten()
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| "未知".into());

    Ok(FileInfo {
        path: p.to_string_lossy().into_owned(),
        name: p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size: metadata.len(),
        modified,
        created,
        is_dir: metadata.is_dir(),
    })
}
