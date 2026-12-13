use crate::action::PaneSide;
use crate::config::SftpSiteProfile;
use crate::fs::drives::DriveInfo;
use crate::fs::viewer::ViewerContent;
use crate::updater::ReleaseInfo;
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct SftpManagerState {
    pub target_side: PaneSide,
    pub selected_site: Option<usize>,
    pub name: String,
    pub host: String,
    pub port: String,
    pub username: String,
    pub use_key: bool,
    pub password: String,
    pub key_path: String,
    pub initial_dir: String,
    pub error: Option<String>,
    pub needs_focus: bool,
}

impl SftpManagerState {
    pub fn new(target_side: PaneSide, sites: &[SftpSiteProfile]) -> Self {
        let default_key = default_ssh_key_path();
        if let Some(first) = sites.first() {
            Self {
                target_side,
                selected_site: Some(0),
                name: first.name.clone(),
                host: first.host.clone(),
                port: first.port.to_string(),
                username: first.username.clone(),
                use_key: first.use_key,
                password: String::new(),
                key_path: if first.key_path.is_empty() {
                    default_key
                } else {
                    first.key_path.clone()
                },
                initial_dir: first.initial_dir.clone(),
                error: None,
                needs_focus: true,
            }
        } else {
            Self {
                target_side,
                selected_site: None,
                name: String::new(),
                host: String::new(),
                port: "22".to_string(),
                username: "root".to_string(),
                use_key: false,
                password: String::new(),
                key_path: default_key,
                initial_dir: ".".to_string(),
                error: None,
                needs_focus: true,
            }
        }
    }

    pub fn load_profile(&mut self, idx: usize, profile: &SftpSiteProfile) {
        self.selected_site = Some(idx);
        self.name = profile.name.clone();
        self.host = profile.host.clone();
        self.port = profile.port.to_string();
        self.username = profile.username.clone();
        self.use_key = profile.use_key;
        self.password.clear();
        self.key_path = if profile.key_path.is_empty() {
            default_ssh_key_path()
        } else {
            profile.key_path.clone()
        };
        self.initial_dir = profile.initial_dir.clone();
        self.error = None;
    }

    pub fn clear_for_new(&mut self) {
        self.selected_site = None;
        self.name.clear();
        self.host.clear();
        self.port = "22".to_string();
        self.username = "root".to_string();
        self.use_key = false;
        self.password.clear();
        self.key_path = default_ssh_key_path();
        self.initial_dir = ".".to_string();
        self.error = None;
        self.needs_focus = true;
    }
}

fn default_ssh_key_path() -> String {
    if let Some(dirs) = directories::UserDirs::new() {
        let ssh = dirs.home_dir().join(".ssh");
        for name in ["id_ed25519", "id_rsa"] {
            let p = ssh.join(name);
            if p.exists() {
                return p.to_string_lossy().into_owned();
            }
        }
        return ssh.join("id_ed25519").to_string_lossy().into_owned();
    }
    String::new()
}

#[derive(Debug, Clone)]
pub struct ViewerModalState {
    pub content: ViewerContent,
    pub hex_mode: bool,
    pub word_wrap: bool,
    pub show_line_numbers: bool,
    pub search_open: bool,
    pub search_query: String,
    pub search_matches: Vec<usize>,
    pub search_match_set: HashSet<usize>,
    pub current_match: usize,
    pub scroll_to_line: Option<usize>,
}

impl ViewerModalState {
    pub fn new(content: ViewerContent) -> Self {
        let hex_mode = content.is_binary;
        Self {
            content,
            hex_mode,
            word_wrap: false,
            show_line_numbers: true,
            search_open: false,
            search_query: String::new(),
            search_matches: Vec::new(),
            search_match_set: HashSet::new(),
            current_match: 0,
            scroll_to_line: None,
        }
    }

    pub fn active_lines(&self) -> &[String] {
        if self.hex_mode {
            &self.content.hex_lines
        } else {
            &self.content.text_lines
        }
    }

    pub fn update_search(&mut self) {
        self.search_matches.clear();
        self.search_match_set.clear();
        self.current_match = 0;
        let q = self.search_query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return;
        }
        let lines = if self.hex_mode {
            &self.content.hex_lines
        } else {
            &self.content.text_lines
        };
        for (i, line) in lines.iter().enumerate() {
            if line.to_ascii_lowercase().contains(&q) {
                self.search_matches.push(i);
                self.search_match_set.insert(i);
            }
        }
        if let Some(&first) = self.search_matches.first() {
            self.scroll_to_line = Some(first);
        }
    }

    pub fn next_match(&mut self) {
        if self.search_matches.is_empty() {
            return;
        }
        self.current_match = (self.current_match + 1) % self.search_matches.len();
        self.scroll_to_line = Some(self.search_matches[self.current_match]);
    }
}

#[derive(Debug, Clone)]
pub struct UserMenuItem {
    pub hotkey: char,
    pub label: &'static str,
    pub description: &'static str,
}

pub const USER_MENU_ITEMS: &[UserMenuItem] = &[
    UserMenuItem {
        hotkey: '1',
        label: "Open Terminal Here",
        description: "Launch Windows Terminal / PowerShell in active directory",
    },
    UserMenuItem {
        hotkey: '2',
        label: "Copy Full Path to Clipboard",
        description: "Copy selected file or directory path to clipboard",
    },
    UserMenuItem {
        hotkey: '3',
        label: "Create New Empty File (Shift+F4)",
        description: "Create a new text file and open in external editor",
    },
    UserMenuItem {
        hotkey: '4',
        label: "Calculate Folder Size",
        description: "Recursively compute size of directory under cursor",
    },
    UserMenuItem {
        hotkey: '5',
        label: "Swap Left & Right Panels (Ctrl+U)",
        description: "Exchange left and right pane directories",
    },
    UserMenuItem {
        hotkey: '6',
        label: "Sync Opposite Panel (Alt+S)",
        description: "Navigate opposite pane to the current directory",
    },
    UserMenuItem {
        hotkey: '7',
        label: "Toggle Hidden & System Files (Ctrl+H)",
        description: "Show or hide Windows hidden/system entries",
    },
    UserMenuItem {
        hotkey: '8',
        label: "SFTP Site Manager / Connect (Ctrl+K)",
        description: "Connect to remote SSH/SFTP server like FileZilla",
    },
];

#[derive(Debug)]
pub enum ActiveModal {
    None,
    Help,
    About,
    UpdateChecking,
    UpdatePrompt {
        release: ReleaseInfo,
    },
    Updating {
        version: String,
        downloaded: u64,
        total: u64,
        installing: bool,
    },
    UserMenu {
        cursor: usize,
    },
    DrivePicker {
        side: PaneSide,
        drives: Vec<DriveInfo>,
        cursor: usize,
    },
    SftpManager(SftpManagerState),
    SftpConnecting {
        endpoint: String,
    },
    MkDir {
        input: String,
        needs_focus: bool,
    },
    NewFile {
        input: String,
        needs_focus: bool,
    },
    Copy {
        sources: Vec<PathBuf>,
        dest_input: String,
        needs_focus: bool,
    },
    Move {
        sources: Vec<PathBuf>,
        dest_input: String,
        needs_focus: bool,
    },
    Rename {
        source: PathBuf,
        new_name: String,
        needs_focus: bool,
    },
    Delete {
        targets: Vec<PathBuf>,
        permanent: bool,
        focus_delete: bool,
    },
    SelectPattern {
        add: bool,
        pattern: String,
        needs_focus: bool,
    },
    Viewer(ViewerModalState),
    Error {
        title: String,
        message: String,
    },
    QuitConfirm {
        focus_yes: bool,
    },
}

impl ActiveModal {
    pub fn is_open(&self) -> bool {
        !matches!(self, ActiveModal::None)
    }
}
