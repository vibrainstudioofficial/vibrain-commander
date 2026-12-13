use chrono::{DateTime, Local};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    ParentDir,
    Directory,
    Executable,
    Archive,
    Regular,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_parent: bool,
    pub is_hidden: bool,
    pub is_system: bool,
    pub size: u64,
    pub modified: Option<DateTime<Local>>,
    pub extension: String,
    pub kind: FileKind,
}

impl FileEntry {
    pub fn parent(parent_path: PathBuf) -> Self {
        Self {
            name: "..".to_string(),
            path: parent_path,
            is_dir: true,
            is_parent: true,
            is_hidden: false,
            is_system: false,
            size: 0,
            modified: None,
            extension: String::new(),
            kind: FileKind::ParentDir,
        }
    }

    pub fn display_size(&self, human_readable: bool) -> String {
        if self.is_parent {
            "UP--DIR".to_string()
        } else if self.is_dir {
            "<DIR>".to_string()
        } else if human_readable {
            format_size_human(self.size)
        } else {
            format_size_exact(self.size)
        }
    }

    pub fn display_modified(&self) -> String {
        format_modified(self.modified)
    }
}

pub fn classify_file(name: &str, is_dir: bool, is_parent: bool) -> (String, FileKind) {
    if is_parent {
        return (String::new(), FileKind::ParentDir);
    }
    if is_dir {
        return (String::new(), FileKind::Directory);
    }

    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let kind = match ext.as_str() {
        "exe" | "bat" | "cmd" | "ps1" | "com" | "msi" | "sh" => FileKind::Executable,
        "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "zst" | "iso" | "cab" => {
            FileKind::Archive
        }
        _ => FileKind::Regular,
    };

    (ext, kind)
}

pub fn format_size_exact(bytes: u64) -> String {
    let s = bytes.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    let len = s.len();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn format_size_human(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;

    let b = bytes as f64;
    if b >= TB {
        format!("{:.1} TB", b / TB)
    } else if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

pub fn format_modified(dt: Option<DateTime<Local>>) -> String {
    match dt {
        Some(t) => t.format("%Y-%m-%d %H:%M").to_string(),
        None => "---- -- -- --:--".to_string(),
    }
}

/// Strips Windows extended-length verbatim path prefix (`\\?\`) for clean UI display.
pub fn clean_display_path(path: &Path) -> String {
    let s = path.to_string_lossy();
    if let Some(stripped) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", stripped)
    } else if let Some(stripped) = s.strip_prefix(r"\\?\") {
        stripped.to_string()
    } else {
        s.into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes_cleanly() {
        assert_eq!(format_size_exact(0), "0");
        assert_eq!(format_size_exact(999), "999");
        assert_eq!(format_size_exact(1_234_567), "1,234,567");
        assert_eq!(format_size_human(512), "512 B");
        assert_eq!(format_size_human(2048), "2.0 KB");
        assert_eq!(format_size_human(5 * 1024 * 1024), "5.0 MB");
    }

    #[test]
    fn classifies_extensions() {
        assert_eq!(classify_file("app.EXE", false, false).1, FileKind::Executable);
        assert_eq!(classify_file("backup.tar.gz", false, false).1, FileKind::Archive);
        assert_eq!(classify_file("notes.txt", false, false).1, FileKind::Regular);
        assert_eq!(classify_file("folder", true, false).1, FileKind::Directory);
    }

    #[test]
    fn cleans_verbatim_prefix() {
        assert_eq!(
            clean_display_path(Path::new(r"\\?\D:\project\commander")),
            r"D:\project\commander"
        );
        assert_eq!(
            clean_display_path(Path::new(r"\\?\UNC\server\share")),
            r"\\server\share"
        );
    }
}
