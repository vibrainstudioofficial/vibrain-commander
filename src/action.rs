use crate::fs::listing::SortKey;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneSide {
    Left,
    Right,
}

impl PaneSide {
    pub fn other(self) -> Self {
        match self {
            PaneSide::Left => PaneSide::Right,
            PaneSide::Right => PaneSide::Left,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Action {
    // Pane focus & navigation
    SwitchPane,
    FocusPane(PaneSide),
    MoveCursor(isize),
    CursorHome,
    CursorEnd,
    EnterSelected,
    GoParent,
    GoRoot,
    OpenDrivePicker(PaneSide),
    ChangeDrive(PaneSide, PathBuf),
    SwapPanels,
    SyncOtherPane,
    RefreshActive,

    // Sorting & view
    SetSort(PaneSide, SortKey),
    ToggleHidden,
    ToggleHumanSizes,
    ToggleTheme,
    NavigateTo(PaneSide, PathBuf),
    NavigateRemote(PaneSide, String),
    OpenSftpManager(PaneSide),
    DisconnectSftp(PaneSide),
    StartQuickFilter,
    ClearQuickFilter,

    // Selection
    ToggleSelectCurrent,
    OpenSelectPattern { add: bool },
    InvertSelection,
    SelectAll,

    // F1 - F10 Classic Operations
    OpenHelp,
    OpenAbout,
    CheckForUpdates { silent: bool },
    OpenUpdateModal,
    OpenUserMenu,
    ViewCurrentFile,
    EditCurrentFile,
    OpenNewFileDialog,
    OpenCopyDialog,
    OpenMoveDialog,
    OpenQuickRenameDialog,
    OpenMkDirDialog,
    OpenDeleteDialog { permanent: bool },
    ToggleMenuBarFocus,
    RequestQuit,

    // User Menu / Utility actions
    OpenTerminalHere,
    CopyPathToClipboard,
    CalcCurrentDirSize,
    InsertFileNameToCmdLine { full_path: bool },
    ExecuteCommandLine,
}
