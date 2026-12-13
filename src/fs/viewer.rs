use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Cap in-memory preview at 2 MiB so huge binaries/videos open instantly without OOM.
pub const MAX_VIEW_BYTES: usize = 2 * 1024 * 1024;
const HEX_PREVIEW_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct ViewerContent {
    pub path: PathBuf,
    pub total_size: u64,
    pub truncated: bool,
    pub is_binary: bool,
    pub raw_bytes: Vec<u8>,
    pub text_lines: Vec<String>,
    pub hex_lines: Vec<String>,
}

impl ViewerContent {
    pub fn load(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let total_size = file.metadata().map(|m| m.len()).unwrap_or(0);

        let mut buf = Vec::new();
        file.by_ref()
            .take((MAX_VIEW_BYTES + 1) as u64)
            .read_to_end(&mut buf)?;

        let truncated = buf.len() > MAX_VIEW_BYTES;
        if truncated {
            buf.truncate(MAX_VIEW_BYTES);
        }

        let probe_len = buf.len().min(8192);
        let is_binary = buf[..probe_len].contains(&0u8);

        let text_lines = if is_binary {
            Vec::new()
        } else {
            let text = String::from_utf8_lossy(&buf);
            text.lines().map(|l| l.to_string()).collect()
        };

        let hex_lines = format_hex_dump(&buf[..buf.len().min(HEX_PREVIEW_BYTES)]);

        Ok(Self {
            path: path.to_path_buf(),
            total_size,
            truncated,
            is_binary,
            raw_bytes: buf,
            text_lines,
            hex_lines,
        })
    }

    pub fn ensure_text_lines(&mut self) {
        if self.text_lines.is_empty() && !self.raw_bytes.is_empty() {
            let text = String::from_utf8_lossy(&self.raw_bytes);
            self.text_lines = text.lines().map(|l| l.to_string()).collect();
        }
    }
}

pub fn format_hex_dump(bytes: &[u8]) -> Vec<String> {
    let mut lines = Vec::with_capacity(bytes.len().div_ceil(16));
    for (chunk_idx, chunk) in bytes.chunks(16).enumerate() {
        let offset = chunk_idx * 16;
        let mut line = format!("{:08X}  ", offset);

        for i in 0..16 {
            if i == 8 {
                line.push(' ');
            }
            if let Some(&b) = chunk.get(i) {
                line.push_str(&format!("{:02X} ", b));
            } else {
                line.push_str("   ");
            }
        }

        line.push_str(" |");
        for &b in chunk {
            let ch = if (0x20..=0x7E).contains(&b) {
                b as char
            } else {
                '.'
            };
            line.push(ch);
        }
        line.push('|');
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn loads_text_and_hex() {
        let mut f = NamedTempFile::new().unwrap();
        writeln!(f, "Hello Norton").unwrap();
        writeln!(f, "Second line").unwrap();

        let content = ViewerContent::load(f.path()).unwrap();
        assert!(!content.is_binary);
        assert!(!content.truncated);
        assert_eq!(content.text_lines.len(), 2);
        assert_eq!(content.text_lines[0], "Hello Norton");
        assert!(!content.hex_lines.is_empty());
    }

    #[test]
    fn detects_binary_files() {
        let mut f = NamedTempFile::new().unwrap();
        f.write_all(&[0x4D, 0x5A, 0x00, 0x90, 0x41]).unwrap();

        let content = ViewerContent::load(f.path()).unwrap();
        assert!(content.is_binary);
        assert!(content.hex_lines[0].contains("4D 5A 00 90 41"));
    }
}
