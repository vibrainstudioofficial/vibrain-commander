use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone)]
pub struct DriveInfo {
    pub letter: char,
    pub root: PathBuf,
    pub label: String,
    pub drive_type: String,
    pub free_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
}

static LABEL_CACHE: OnceLock<Mutex<HashMap<char, String>>> = OnceLock::new();

#[cfg(windows)]
fn query_single_volume_label(root_str: &str) -> String {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW;
    use windows_sys::Win32::System::Diagnostics::Debug::{
        SetThreadErrorMode, SEM_FAILCRITICALERRORS,
    };

    let wide: Vec<u16> = OsStr::new(root_str)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut prev_mode: u32 = 0;
        SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut prev_mode);

        let mut vol_buf = [0u16; 261];
        let ok = GetVolumeInformationW(
            wide.as_ptr(),
            vol_buf.as_mut_ptr(),
            vol_buf.len() as u32,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        );

        SetThreadErrorMode(prev_mode, std::ptr::null_mut());

        if ok != 0 {
            let len = vol_buf.iter().position(|&c| c == 0).unwrap_or(0);
            String::from_utf16_lossy(&vol_buf[..len])
        } else {
            String::new()
        }
    }
}

#[cfg(not(windows))]
fn query_single_volume_label(_root_str: &str) -> String {
    String::new()
}

#[cfg(windows)]
pub fn list_drives() -> Vec<DriveInfo> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    };
    use windows_sys::Win32::System::Diagnostics::Debug::{
        SetThreadErrorMode, SEM_FAILCRITICALERRORS,
    };

    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    const DRIVE_REMOTE: u32 = 4;
    const DRIVE_CDROM: u32 = 5;
    const DRIVE_RAMDISK: u32 = 6;

    let mut result = Vec::new();

    unsafe {
        let mut prev_mode: u32 = 0;
        SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut prev_mode);

        let mask = GetLogicalDrives();
        for bit in 0..26u32 {
            if (mask & (1 << bit)) == 0 {
                continue;
            }
            let letter = (b'A' + bit as u8) as char;
            let root_str = format!("{}:\\", letter);
            let wide: Vec<u16> = OsStr::new(&root_str)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();

            let dtype = GetDriveTypeW(wide.as_ptr());
            let drive_type = match dtype {
                DRIVE_FIXED => "Fixed",
                DRIVE_REMOVABLE => "Removable",
                DRIVE_REMOTE => "Network",
                DRIVE_CDROM => "CD/DVD",
                DRIVE_RAMDISK => "RAM Disk",
                _ => "Drive",
            }
            .to_string();

            // Skip slow blocking probes on CD/DVD drives
            let (label, free_bytes, total_bytes) = if dtype == DRIVE_CDROM {
                (String::new(), None, None)
            } else {
                let mut vol_buf = [0u16; 261];
                let vol_ok = GetVolumeInformationW(
                    wide.as_ptr(),
                    vol_buf.as_mut_ptr(),
                    vol_buf.len() as u32,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    0,
                );
                let label = if vol_ok != 0 {
                    let len = vol_buf.iter().position(|&c| c == 0).unwrap_or(0);
                    String::from_utf16_lossy(&vol_buf[..len])
                } else {
                    String::new()
                };

                let mut free_avail: u64 = 0;
                let mut total: u64 = 0;
                let mut total_free: u64 = 0;
                let space_ok = GetDiskFreeSpaceExW(
                    wide.as_ptr(),
                    &mut free_avail,
                    &mut total,
                    &mut total_free,
                );
                let (free_b, total_b) = if space_ok != 0 {
                    (Some(free_avail), Some(total))
                } else {
                    (None, None)
                };
                (label, free_b, total_b)
            };

            result.push(DriveInfo {
                letter,
                root: PathBuf::from(&root_str),
                label,
                drive_type,
                free_bytes,
                total_bytes,
            });
        }

        SetThreadErrorMode(prev_mode, std::ptr::null_mut());
    }

    result
}

#[cfg(not(windows))]
pub fn list_drives() -> Vec<DriveInfo> {
    vec![DriveInfo {
        letter: '/',
        root: PathBuf::from("/"),
        label: "Root".to_string(),
        drive_type: "Fixed".to_string(),
        free_bytes: None,
        total_bytes: None,
    }]
}

#[cfg(windows)]
pub fn drive_space(path: &Path) -> Option<(u64, u64)> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows_sys::Win32::System::Diagnostics::Debug::{
        SetThreadErrorMode, SEM_FAILCRITICALERRORS,
    };

    let wide: Vec<u16> = OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut prev_mode: u32 = 0;
        SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut prev_mode);

        let mut free_avail: u64 = 0;
        let mut total: u64 = 0;
        let mut total_free: u64 = 0;
        let ok = GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_avail,
            &mut total,
            &mut total_free,
        );

        SetThreadErrorMode(prev_mode, std::ptr::null_mut());

        if ok != 0 {
            Some((free_avail, total))
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
pub fn drive_space(_path: &Path) -> Option<(u64, u64)> {
    None
}

/// Fast single-drive label lookup with in-memory cache (never scans all 26 drives!).
pub fn drive_label_for_path(path: &Path) -> String {
    let s = path.to_string_lossy();
    let clean = s.strip_prefix(r"\\?\").unwrap_or(&s);
    let mut chars = clean.chars();
    if let (Some(letter), Some(':')) = (chars.next(), chars.next()) {
        let upper = letter.to_ascii_uppercase();
        let cache = LABEL_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Ok(guard) = cache.lock() {
            if let Some(cached) = guard.get(&upper) {
                return cached.clone();
            }
        }
        let root_str = format!("{}:\\", upper);
        let label = query_single_volume_label(&root_str);
        let formatted = if label.is_empty() {
            format!("{}:", upper)
        } else {
            format!("{}: {}", upper, label)
        };
        if let Ok(mut guard) = cache.lock() {
            guard.insert(upper, formatted.clone());
        }
        return formatted;
    }
    String::new()
}
