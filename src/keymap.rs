use crate::action::{Action, PaneSide};
use crate::fs::listing::SortKey;
use egui::{Context, Key, Modifiers};

/// Translates global dual-pane keyboard shortcuts into `Action`s.
/// Should only be invoked when no modal is open and no text input has focus.
pub fn collect_pane_actions(
    ctx: &Context,
    active_side: PaneSide,
    cmdline_empty: bool,
    quick_filter_active: bool,
) -> Vec<Action> {
    let mut actions = Vec::new();

    ctx.input(|i| {
        let mods: Modifiers = i.modifiers;

        // Alt+F1 / Alt+F2: Drive picker for Left / Right panel
        if mods.alt && i.key_pressed(Key::F1) {
            actions.push(Action::OpenDrivePicker(PaneSide::Left));
            return;
        }
        if mods.alt && i.key_pressed(Key::F2) {
            actions.push(Action::OpenDrivePicker(PaneSide::Right));
            return;
        }

        // Ctrl+F3..F7: Sorting
        if mods.ctrl && !mods.alt {
            if i.key_pressed(Key::F3) {
                actions.push(Action::SetSort(active_side, SortKey::Name));
                return;
            }
            if i.key_pressed(Key::F4) {
                actions.push(Action::SetSort(active_side, SortKey::Extension));
                return;
            }
            if i.key_pressed(Key::F5) {
                actions.push(Action::SetSort(active_side, SortKey::Modified));
                return;
            }
            if i.key_pressed(Key::F6) {
                actions.push(Action::SetSort(active_side, SortKey::Size));
                return;
            }
            if i.key_pressed(Key::F7) {
                actions.push(Action::SetSort(active_side, SortKey::Unsorted));
                return;
            }
        }

        // Function Keys F1..F10
        if !mods.ctrl && !mods.alt {
            if i.key_pressed(Key::F1) {
                actions.push(Action::OpenHelp);
                return;
            }
            if i.key_pressed(Key::F2) {
                actions.push(Action::OpenUserMenu);
                return;
            }
            if i.key_pressed(Key::F3) {
                actions.push(Action::ViewCurrentFile);
                return;
            }
            if i.key_pressed(Key::F4) {
                if mods.shift {
                    actions.push(Action::OpenNewFileDialog);
                } else {
                    actions.push(Action::EditCurrentFile);
                }
                return;
            }
            if i.key_pressed(Key::F5) {
                actions.push(Action::OpenCopyDialog);
                return;
            }
            if i.key_pressed(Key::F6) {
                if mods.shift {
                    actions.push(Action::OpenQuickRenameDialog);
                } else {
                    actions.push(Action::OpenMoveDialog);
                }
                return;
            }
            if i.key_pressed(Key::F7) {
                actions.push(Action::OpenMkDirDialog);
                return;
            }
            if i.key_pressed(Key::F8) {
                actions.push(Action::OpenDeleteDialog {
                    permanent: mods.shift,
                });
                return;
            }
            if i.key_pressed(Key::F9) {
                actions.push(Action::ToggleMenuBarFocus);
                return;
            }
            if i.key_pressed(Key::F10) {
                actions.push(Action::RequestQuit);
                return;
            }
        }

        // Ctrl / Alt combos
        if mods.ctrl && !mods.alt {
            if i.key_pressed(Key::U) {
                actions.push(Action::SwapPanels);
                return;
            }
            if i.key_pressed(Key::K) {
                actions.push(Action::OpenSftpManager(active_side));
                return;
            }
            if i.key_pressed(Key::R) {
                actions.push(Action::RefreshActive);
                return;
            }
            if i.key_pressed(Key::H) || i.key_pressed(Key::Period) {
                actions.push(Action::ToggleHidden);
                return;
            }
            if i.key_pressed(Key::S) {
                actions.push(Action::StartQuickFilter);
                return;
            }
            if i.key_pressed(Key::A) {
                actions.push(Action::SelectAll);
                return;
            }
            if i.key_pressed(Key::Backslash) {
                actions.push(Action::GoRoot);
                return;
            }
            if i.key_pressed(Key::Equals) {
                actions.push(Action::SyncOtherPane);
                return;
            }
            if i.key_pressed(Key::Enter) {
                actions.push(Action::InsertFileNameToCmdLine {
                    full_path: mods.shift,
                });
                return;
            }
            if mods.shift && i.key_pressed(Key::C) {
                actions.push(Action::CopyPathToClipboard);
                return;
            }
        }

        if mods.alt && !mods.ctrl && i.key_pressed(Key::S) {
            actions.push(Action::SyncOtherPane);
            return;
        }

        // Escape clears quick filter
        if i.key_pressed(Key::Escape) && quick_filter_active {
            actions.push(Action::ClearQuickFilter);
            return;
        }

        // Navigation
        if !mods.ctrl && !mods.alt {
            if i.key_pressed(Key::Tab) {
                actions.push(Action::SwitchPane);
            }
            if i.key_pressed(Key::ArrowUp) {
                actions.push(Action::MoveCursor(-1));
            }
            if i.key_pressed(Key::ArrowDown) {
                actions.push(Action::MoveCursor(1));
            }
            if i.key_pressed(Key::PageUp) {
                actions.push(Action::MoveCursor(-20));
            }
            if i.key_pressed(Key::PageDown) {
                actions.push(Action::MoveCursor(20));
            }
            if i.key_pressed(Key::Home) {
                actions.push(Action::CursorHome);
            }
            if i.key_pressed(Key::End) {
                actions.push(Action::CursorEnd);
            }
            if i.key_pressed(Key::Enter) {
                if cmdline_empty {
                    actions.push(Action::EnterSelected);
                } else {
                    actions.push(Action::ExecuteCommandLine);
                }
            }
            if i.key_pressed(Key::Backspace) {
                actions.push(Action::GoParent);
            }
            if i.key_pressed(Key::Insert) {
                actions.push(Action::ToggleSelectCurrent);
            }
            if i.key_pressed(Key::Space) && cmdline_empty {
                actions.push(Action::ToggleSelectCurrent);
            }
            if i.key_pressed(Key::Slash) {
                actions.push(Action::StartQuickFilter);
            }
            if i.key_pressed(Key::Delete) {
                actions.push(Action::OpenDeleteDialog {
                    permanent: mods.shift,
                });
            }

            // Text events for +, -, * wildcard selection (works for both numpad and keyboard)
            for ev in &i.events {
                if let egui::Event::Text(txt) = ev {
                    match txt.as_str() {
                        "+" => actions.push(Action::OpenSelectPattern { add: true }),
                        "-" => actions.push(Action::OpenSelectPattern { add: false }),
                        "*" => actions.push(Action::InvertSelection),
                        _ => {}
                    }
                }
            }
        }
    });

    actions
}
