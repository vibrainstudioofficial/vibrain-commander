use crate::fs::entry::{classify_file, FileEntry};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortKey {
    Name,
    Extension,
    Modified,
    Size,
    Unsorted,
}

impl SortKey {
    pub fn label(self) -> &'static str {
        match self {
            SortKey::Name => "Name",
            SortKey::Extension => "Ext",
            SortKey::Modified => "Modified",
            SortKey::Size => "Size",
            SortKey::Unsorted => "Unsorted",
        }
    }
}

pub fn read_directory(dir: &Path) -> io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();

    if let Some(parent) = dir.parent() {
        entries.push(FileEntry::parent(parent.to_path_buf()));
    }

    let read_dir = fs::read_dir(dir)?;
    for item in read_dir {
        let Ok(dir_entry) = item else {
            continue;
        };
        let path = dir_entry.path();
        let name = dir_entry.file_name().to_string_lossy().into_owned();

        let metadata = dir_entry.metadata().ok();
        let (is_dir, size, modified, is_hidden, is_system) = match metadata {
            Some(meta) => {
                let is_dir = meta.is_dir();
                let size = if is_dir { 0 } else { meta.len() };
                let modified = meta.modified().ok().map(DateTime::<Local>::from);
                let (hidden, system) = extract_hidden_system(&name, &meta);
                (is_dir, size, modified, hidden, system)
            }
            None => {
                let is_dir = dir_entry
                    .file_type()
                    .map(|ft| ft.is_dir())
                    .unwrap_or(false);
                (is_dir, 0, None, name.starts_with('.'), false)
            }
        };

        let (extension, kind) = classify_file(&name, is_dir, false);
        entries.push(FileEntry {
            name,
            path,
            is_dir,
            is_parent: false,
            is_hidden,
            is_system,
            size,
            modified,
            extension,
            kind,
        });
    }

    Ok(entries)
}

#[cfg(windows)]
fn extract_hidden_system(name: &str, meta: &fs::Metadata) -> (bool, bool) {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;

    let attrs = meta.file_attributes();
    let hidden = (attrs & FILE_ATTRIBUTE_HIDDEN) != 0 || name.starts_with('.');
    let system = (attrs & FILE_ATTRIBUTE_SYSTEM) != 0;
    (hidden, system)
}

#[cfg(not(windows))]
fn extract_hidden_system(name: &str, _meta: &fs::Metadata) -> (bool, bool) {
    (name.starts_with('.'), false)
}

pub fn compute_visible_indices(
    entries: &[FileEntry],
    show_hidden: bool,
    quick_filter: Option<&str>,
    sort_by: SortKey,
    sort_asc: bool,
) -> Vec<usize> {
    let filter_lower = quick_filter
        .map(|f| f.trim().to_ascii_lowercase())
        .filter(|f| !f.is_empty());

    let mut parent_idx: Option<usize> = None;
    let mut others: Vec<usize> = Vec::with_capacity(entries.len());

    for (idx, entry) in entries.iter().enumerate() {
        if entry.is_parent {
            parent_idx = Some(idx);
            continue;
        }
        if !show_hidden && (entry.is_hidden || entry.is_system) {
            continue;
        }
        if let Some(ref flt) = filter_lower {
            if !entry.name.to_ascii_lowercase().contains(flt) {
                continue;
            }
        }
        others.push(idx);
    }

    if sort_by != SortKey::Unsorted {
        others.sort_by(|&a, &b| {
            let ea = &entries[a];
            let eb = &entries[b];

            // Directories always come first (classic Norton Commander behavior)
            match (ea.is_dir, eb.is_dir) {
                (true, false) => return Ordering::Less,
                (false, true) => return Ordering::Greater,
                _ => {}
            }

            let ord = match sort_by {
                SortKey::Name => cmp_name(ea, eb),
                SortKey::Extension => ea
                    .extension
                    .cmp(&eb.extension)
                    .then_with(|| cmp_name(ea, eb)),
                SortKey::Size => ea.size.cmp(&eb.size).then_with(|| cmp_name(ea, eb)),
                SortKey::Modified => ea
                    .modified
                    .cmp(&eb.modified)
                    .then_with(|| cmp_name(ea, eb)),
                SortKey::Unsorted => Ordering::Equal,
            };

            if sort_asc { ord } else { ord.reverse() }
        });
    }

    let mut visible = Vec::with_capacity(others.len() + 1);
    if let Some(p) = parent_idx {
        visible.push(p);
    }
    visible.extend(others);
    visible
}

fn cmp_name(a: &FileEntry, b: &FileEntry) -> Ordering {
    a.name
        .bytes()
        .map(|ch| ch.to_ascii_lowercase())
        .cmp(b.name.bytes().map(|ch| ch.to_ascii_lowercase()))
        .then_with(|| a.name.cmp(&b.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn reads_and_sorts_directories_first() {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join("z_folder")).unwrap();
        fs::create_dir(dir.path().join("a_folder")).unwrap();
        File::create(dir.path().join("beta.txt")).unwrap().write_all(b"12345").unwrap();
        File::create(dir.path().join("alpha.rs")).unwrap().write_all(b"1").unwrap();
        File::create(dir.path().join(".hidden")).unwrap();

        let entries = read_directory(dir.path()).unwrap();

        // Hide hidden files, sort by Name asc
        let vis = compute_visible_indices(&entries, false, None, SortKey::Name, true);
        let names: Vec<&str> = vis.iter().map(|&i| entries[i].name.as_str()).collect();
        assert_eq!(names, vec!["..", "a_folder", "z_folder", "alpha.rs", "beta.txt"]);

        // Sort by Size desc
        let vis_size = compute_visible_indices(&entries, false, None, SortKey::Size, false);
        let names_size: Vec<&str> = vis_size.iter().map(|&i| entries[i].name.as_str()).collect();
        assert_eq!(names_size, vec!["..", "z_folder", "a_folder", "beta.txt", "alpha.rs"]);

        // Show hidden files + quick filter
        let vis_flt = compute_visible_indices(&entries, true, Some("hid"), SortKey::Name, true);
        let names_flt: Vec<&str> = vis_flt.iter().map(|&i| entries[i].name.as_str()).collect();
        assert_eq!(names_flt, vec!["..", ".hidden"]);
    }
}
