use crate::fs::drives::{drive_label_for_path, drive_space};
use crate::fs::entry::{clean_display_path, FileEntry};
use crate::fs::listing::{compute_visible_indices, read_directory, SortKey};
use crate::sftp::path::{remote_file_name, remote_normalize, remote_parent};
use crate::sftp::SftpClient;
use glob_match::glob_match;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug)]
pub struct PaneState {
    pub current_dir: PathBuf,
    pub sftp: Option<Arc<SftpClient>>,
    pub remote_dir: String,
    pub entries: Vec<FileEntry>,
    pub visible_indices: Vec<usize>,
    pub cursor: usize,
    pub selected: HashSet<PathBuf>,
    pub sort_by: SortKey,
    pub sort_asc: bool,
    pub show_hidden: bool,
    pub quick_filter: String,
    pub quick_filter_active: bool,
    pub free_space_bytes: Option<u64>,
    pub total_space_bytes: Option<u64>,
    pub drive_label: String,
    pub scroll_to_cursor: bool,
    pub last_error: Option<String>,
    pub calculated_dir_sizes: HashMap<PathBuf, u64>,
}

impl PaneState {
    pub fn new(initial_dir: PathBuf, sort_by: SortKey, sort_asc: bool, show_hidden: bool) -> Self {
        let mut pane = Self {
            current_dir: initial_dir.clone(),
            sftp: None,
            remote_dir: "/".to_string(),
            entries: Vec::new(),
            visible_indices: Vec::new(),
            cursor: 0,
            selected: HashSet::new(),
            sort_by,
            sort_asc,
            show_hidden,
            quick_filter: String::new(),
            quick_filter_active: false,
            free_space_bytes: None,
            total_space_bytes: None,
            drive_label: String::new(),
            scroll_to_cursor: true,
            last_error: None,
            calculated_dir_sizes: HashMap::new(),
        };
        let _ = pane.load_dir(initial_dir, None);
        pane
    }

    pub fn is_remote(&self) -> bool {
        self.sftp.is_some()
    }

    pub fn sftp_endpoint(&self) -> Option<String> {
        self.sftp.as_ref().map(|c| c.display_endpoint())
    }

    pub fn display_dir(&self) -> String {
        if self.sftp.is_some() {
            self.remote_dir.clone()
        } else {
            clean_display_path(&self.current_dir)
        }
    }

    pub fn connect_sftp(
        &mut self,
        client: Arc<SftpClient>,
        start_dir: String,
    ) -> Result<(), String> {
        let norm = remote_normalize(&start_dir);
        let entries = client.read_dir(&norm)?;
        if let Some(old) = self.sftp.take() {
            old.disconnect();
        }
        self.sftp = Some(client);
        self.remote_dir = norm;
        self.entries = entries;
        self.selected.clear();
        self.quick_filter.clear();
        self.quick_filter_active = false;
        self.calculated_dir_sizes.clear();
        self.free_space_bytes = None;
        self.total_space_bytes = None;
        self.drive_label.clear();
        self.last_error = None;
        self.rebuild_visible();
        self.cursor = 0;
        self.scroll_to_cursor = true;
        Ok(())
    }

    pub fn disconnect_sftp(&mut self) {
        if let Some(client) = self.sftp.take() {
            client.disconnect();
        }
        let local = self.current_dir.clone();
        let _ = self.load_dir(local, None);
    }

    pub fn load_remote_dir(
        &mut self,
        remote_path: String,
        highlight_name: Option<&str>,
    ) -> Result<(), String> {
        let Some(client) = self.sftp.as_ref().map(Arc::clone) else {
            return Err("Not connected to SFTP.".to_string());
        };
        let norm = remote_normalize(&remote_path);
        let entries = client.read_dir(&norm)?;
        self.remote_dir = norm;
        self.entries = entries;
        self.selected.clear();
        self.quick_filter.clear();
        self.quick_filter_active = false;
        self.calculated_dir_sizes.clear();
        self.last_error = None;
        self.rebuild_visible();

        if let Some(target_name) = highlight_name {
            if let Some(pos) = self.visible_indices.iter().position(|&idx| {
                self.entries[idx].name.eq_ignore_ascii_case(target_name)
            }) {
                self.cursor = pos;
            } else {
                self.cursor = 0;
            }
        } else {
            self.cursor = 0;
        }
        self.scroll_to_cursor = true;
        Ok(())
    }

    pub fn load_dir(&mut self, dir: PathBuf, highlight_name: Option<&str>) -> Result<(), String> {
        let entries = read_directory(&dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
        if let Some(old) = self.sftp.take() {
            old.disconnect();
        }
        self.current_dir = dir;
        self.entries = entries;
        self.selected.clear();
        self.quick_filter.clear();
        self.quick_filter_active = false;
        self.calculated_dir_sizes.clear();
        self.last_error = None;

        if let Some((free, total)) = drive_space(&self.current_dir) {
            self.free_space_bytes = Some(free);
            self.total_space_bytes = Some(total);
        } else {
            self.free_space_bytes = None;
            self.total_space_bytes = None;
        }
        self.drive_label = drive_label_for_path(&self.current_dir);

        self.rebuild_visible();

        if let Some(target_name) = highlight_name {
            if let Some(pos) = self.visible_indices.iter().position(|&idx| {
                self.entries[idx]
                    .name
                    .eq_ignore_ascii_case(target_name)
            }) {
                self.cursor = pos;
            } else {
                self.cursor = 0;
            }
        } else {
            self.cursor = 0;
        }
        self.scroll_to_cursor = true;
        Ok(())
    }

    pub fn refresh(&mut self, highlight_name: Option<&str>) {
        let prev_name = highlight_name
            .map(|s| s.to_string())
            .or_else(|| self.current_entry().map(|e| e.name.clone()));
        let prev_selected = self.selected.clone();
        let prev_filter = self.quick_filter.clone();
        let prev_filter_active = self.quick_filter_active;

        let read_res = if let Some(ref client) = self.sftp {
            client.read_dir(&self.remote_dir)
        } else {
            read_directory(&self.current_dir).map_err(|e| e.to_string())
        };

        match read_res {
            Ok(entries) => {
                let existing_paths: HashSet<PathBuf> =
                    entries.iter().map(|e| e.path.clone()).collect();
                self.entries = entries;
                self.selected = prev_selected
                    .into_iter()
                    .filter(|p| existing_paths.contains(p))
                    .collect();
                self.quick_filter = prev_filter;
                self.quick_filter_active = prev_filter_active;
                self.last_error = None;

                if self.sftp.is_none() {
                    if let Some((free, total)) = drive_space(&self.current_dir) {
                        self.free_space_bytes = Some(free);
                        self.total_space_bytes = Some(total);
                    }
                }
                self.rebuild_visible();

                if let Some(name) = prev_name {
                    if let Some(pos) = self.visible_indices.iter().position(|&idx| {
                        self.entries[idx].name.eq_ignore_ascii_case(&name)
                    }) {
                        self.cursor = pos;
                    } else {
                        self.clamp_cursor();
                    }
                } else {
                    self.clamp_cursor();
                }
                self.scroll_to_cursor = true;
            }
            Err(e) => {
                self.last_error = Some(e);
            }
        }
    }

    pub fn rebuild_visible(&mut self) {
        let current_path = self.current_entry().map(|e| e.path.clone());
        let filter_opt = if self.quick_filter.is_empty() {
            None
        } else {
            Some(self.quick_filter.as_str())
        };
        self.visible_indices = compute_visible_indices(
            &self.entries,
            self.show_hidden,
            filter_opt,
            self.sort_by,
            self.sort_asc,
        );

        if let Some(path) = current_path {
            if let Some(pos) = self
                .visible_indices
                .iter()
                .position(|&idx| self.entries[idx].path == path)
            {
                self.cursor = pos;
                return;
            }
        }
        self.clamp_cursor();
    }

    pub fn clamp_cursor(&mut self) {
        if self.visible_indices.is_empty() {
            self.cursor = 0;
        } else if self.cursor >= self.visible_indices.len() {
            self.cursor = self.visible_indices.len() - 1;
        }
    }

    pub fn current_entry(&self) -> Option<&FileEntry> {
        self.visible_indices
            .get(self.cursor)
            .and_then(|&idx| self.entries.get(idx))
    }

    pub fn move_cursor(&mut self, delta: isize) {
        if self.visible_indices.is_empty() {
            self.cursor = 0;
            return;
        }
        let max = self.visible_indices.len() - 1;
        let next = (self.cursor as isize + delta).clamp(0, max as isize) as usize;
        if next != self.cursor {
            self.cursor = next;
            self.scroll_to_cursor = true;
        }
    }

    pub fn cursor_home(&mut self) {
        if !self.visible_indices.is_empty() {
            self.cursor = 0;
            self.scroll_to_cursor = true;
        }
    }

    pub fn cursor_end(&mut self) {
        if !self.visible_indices.is_empty() {
            self.cursor = self.visible_indices.len() - 1;
            self.scroll_to_cursor = true;
        }
    }

    pub fn go_parent(&mut self) -> Result<(), String> {
        if self.sftp.is_some() {
            let Some(parent) = remote_parent(&self.remote_dir) else {
                return Ok(());
            };
            let leaving = remote_file_name(&self.remote_dir);
            return self.load_remote_dir(parent, Some(&leaving));
        }

        let Some(parent) = self.current_dir.parent().map(|p| p.to_path_buf()) else {
            return Ok(());
        };
        let leaving_name = self
            .current_dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned());
        self.load_dir(parent, leaving_name.as_deref())
    }

    pub fn go_root(&mut self) -> Result<(), String> {
        if self.sftp.is_some() {
            if self.remote_dir != "/" {
                self.load_remote_dir("/".to_string(), None)?;
            }
            return Ok(());
        }

        let mut root = self.current_dir.clone();
        while let Some(p) = root.parent() {
            root = p.to_path_buf();
        }
        if root != self.current_dir {
            self.load_dir(root, None)?;
        }
        Ok(())
    }

    pub fn set_sort(&mut self, key: SortKey) {
        if self.sort_by == key && key != SortKey::Unsorted {
            self.sort_asc = !self.sort_asc;
        } else {
            self.sort_by = key;
            self.sort_asc = true;
        }
        self.rebuild_visible();
        self.scroll_to_cursor = true;
    }

    pub fn toggle_select_current(&mut self) {
        if let Some(entry) = self.current_entry().cloned() {
            if !entry.is_parent && !self.selected.remove(&entry.path) {
                self.selected.insert(entry.path);
            }
            self.move_cursor(1);
        }
    }

    pub fn toggle_select_at(&mut self, visible_row: usize) {
        if let Some(&idx) = self.visible_indices.get(visible_row) {
            let entry = &self.entries[idx];
            if !entry.is_parent && !self.selected.remove(&entry.path) {
                self.selected.insert(entry.path.clone());
            }
        }
    }

    pub fn select_by_pattern(&mut self, pattern: &str, add: bool) {
        let pat = pattern.trim().to_ascii_lowercase();
        if pat.is_empty() {
            return;
        }
        for &idx in &self.visible_indices {
            let entry = &self.entries[idx];
            if entry.is_parent {
                continue;
            }
            let name_lower = entry.name.to_ascii_lowercase();
            if glob_match(&pat, &name_lower) {
                if add {
                    self.selected.insert(entry.path.clone());
                } else {
                    self.selected.remove(&entry.path);
                }
            }
        }
    }

    pub fn invert_selection(&mut self) {
        for &idx in &self.visible_indices {
            let entry = &self.entries[idx];
            if entry.is_parent || entry.is_dir {
                continue;
            }
            if !self.selected.remove(&entry.path) {
                self.selected.insert(entry.path.clone());
            }
        }
    }

    pub fn select_all(&mut self) {
        for &idx in &self.visible_indices {
            let entry = &self.entries[idx];
            if !entry.is_parent {
                self.selected.insert(entry.path.clone());
            }
        }
    }

    /// Returns selected items if any, otherwise the entry under cursor (excluding `..`).
    pub fn target_paths(&self) -> Vec<PathBuf> {
        if !self.selected.is_empty() {
            let mut ordered: Vec<PathBuf> = self
                .visible_indices
                .iter()
                .filter_map(|&idx| {
                    let e = &self.entries[idx];
                    if self.selected.contains(&e.path) {
                        Some(e.path.clone())
                    } else {
                        None
                    }
                })
                .collect();
            if ordered.is_empty() {
                ordered = self.selected.iter().cloned().collect();
            }
            ordered
        } else if let Some(entry) = self.current_entry() {
            if entry.is_parent {
                Vec::new()
            } else {
                vec![entry.path.clone()]
            }
        } else {
            Vec::new()
        }
    }

    pub fn selected_summary(&self) -> (usize, u64) {
        if self.selected.is_empty() {
            return (0, 0);
        }
        let mut count = 0usize;
        let mut bytes = 0u64;
        for entry in &self.entries {
            if self.selected.contains(&entry.path) {
                count += 1;
                if entry.is_dir {
                    bytes += self
                        .calculated_dir_sizes
                        .get(&entry.path)
                        .copied()
                        .unwrap_or(0);
                } else {
                    bytes += entry.size;
                }
            }
        }
        (count, bytes)
    }

    pub fn calculated_size_for(&self, path: &Path) -> Option<u64> {
        self.calculated_dir_sizes.get(path).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn pane_navigation_and_selection_work() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("alpha.rs"), "fn main(){}").unwrap();
        fs::write(tmp.path().join("beta.txt"), "hello world").unwrap();
        fs::create_dir(tmp.path().join("sub")).unwrap();

        let mut pane = PaneState::new(tmp.path().to_path_buf(), SortKey::Name, true, false);
        assert_eq!(pane.visible_indices.len(), 4);
        assert_eq!(pane.current_entry().unwrap().name, "..");

        pane.move_cursor(2);
        assert_eq!(pane.current_entry().unwrap().name, "alpha.rs");

        pane.toggle_select_current();
        assert_eq!(pane.selected.len(), 1);
        assert_eq!(pane.current_entry().unwrap().name, "beta.txt");

        pane.invert_selection();
        assert_eq!(pane.selected.len(), 1);
        assert!(pane.selected.contains(&tmp.path().join("beta.txt")));

        pane.select_by_pattern("*.rs", true);
        assert_eq!(pane.selected.len(), 2);

        pane.select_by_pattern("*.txt", false);
        assert_eq!(pane.selected.len(), 1);
        assert!(pane.selected.contains(&tmp.path().join("alpha.rs")));
    }
}
