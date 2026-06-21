use serde::Serialize;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Serialize, Clone, Debug)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
}

/// List the contents of a directory.
pub fn list_directory(path: &str) -> Result<Vec<DirEntry>, String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err("路径不存在".into());
    }
    if !p.is_dir() {
        return Err("路径不是一个目录".into());
    }

    let mut entries: Vec<DirEntry> = Vec::new();
    let mut dirs: Vec<DirEntry> = Vec::new();
    let mut files: Vec<DirEntry> = Vec::new();

    for entry in std::fs::read_dir(p).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let ft = entry.file_type().map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();

        // Skip hidden files/dirs
        if name.starts_with('.') {
            continue;
        }

        let de = DirEntry {
            path: entry.path().to_string_lossy().into_owned(),
            size: entry.metadata().map(|m| m.len()).unwrap_or(0),
            is_dir: ft.is_dir(),
            name,
        };

        if de.is_dir {
            dirs.push(de);
        } else {
            files.push(de);
        }
    }

    // Sort: directories first (alphabetical), then files (alphabetical)
    dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    entries.extend(dirs);
    entries.extend(files);

    Ok(entries)
}

/// Recursively find all project files with an optional extension filter.
pub fn get_project_files(dir: &str, extension: Option<&str>) -> Result<Vec<String>, String> {
    let p = Path::new(dir);
    if !p.exists() || !p.is_dir() {
        return Err("路径不存在或不是目录".into());
    }

    let mut files = Vec::new();
    for entry in WalkDir::new(p)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !name.starts_with('.') && name != "node_modules" && name != "target"
        })
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_type().is_file() {
            if let Some(ext) = extension {
                if entry
                    .path()
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e == ext)
                    .unwrap_or(false)
                {
                    files.push(entry.path().to_string_lossy().into_owned());
                }
            } else {
                files.push(entry.path().to_string_lossy().into_owned());
            }
        }
    }

    files.sort();
    Ok(files)
}
