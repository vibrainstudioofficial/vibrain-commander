pub mod drive_picker;
pub mod file_ops;
pub mod help_and_menu;
pub mod progress;
pub mod sftp_manager;
pub mod update_modal;
pub mod viewer_modal;

use crate::action::{Action, PaneSide};
use crate::config::SftpSiteProfile;
use crate::fs::ops::ConflictDecision;
use crate::sftp::SftpConnectParams;
use crate::state::job::ActiveJob;
use crate::state::modal::ActiveModal;
use crate::theme::Palette;
use crate::updater::ReleaseInfo;
use egui::Context;
use std::path::PathBuf;

pub enum ModalOutcome {
    None,
    Close,
    ConfirmMkDir(String),
    ConfirmNewFile(String),
    ConfirmCopy {
        sources: Vec<PathBuf>,
        dest: String,
    },
    ConfirmMove {
        sources: Vec<PathBuf>,
        dest: String,
    },
    ConfirmRename {
        source: PathBuf,
        new_name: String,
    },
    ConfirmDelete {
        targets: Vec<PathBuf>,
        permanent: bool,
    },
    ConfirmSelectPattern {
        add: bool,
        pattern: String,
    },
    PickDrive {
        side: PaneSide,
        root: PathBuf,
    },
    StartSftpConnect {
        side: PaneSide,
        params: SftpConnectParams,
    },
    CancelSftpConnect,
    StartSilentUpdate(ReleaseInfo),
    CancelSilentUpdate,
    RunAction(Action),
    ConfirmQuit,
}

pub enum JobModalOutcome {
    None,
    CancelJob,
    ConflictResponse(ConflictDecision),
}

pub fn show_active_modal(
    ctx: &Context,
    modal: &mut ActiveModal,
    sftp_sites: &mut Vec<SftpSiteProfile>,
    sites_dirty: &mut bool,
    logo: Option<&egui::TextureHandle>,
    pal: &Palette,
) -> ModalOutcome {
    match modal {
        ActiveModal::None => ModalOutcome::None,
        ActiveModal::Help => help_and_menu::show_help_modal(ctx, pal),
        ActiveModal::About => help_and_menu::show_about_modal(ctx, logo, pal),
        ActiveModal::UpdateChecking => update_modal::show_update_checking_modal(ctx, pal),
        ActiveModal::UpdatePrompt { release } => {
            update_modal::show_update_prompt_modal(ctx, release, pal)
        }
        ActiveModal::Updating {
            version,
            downloaded,
            total,
            installing,
        } => update_modal::show_updating_modal(
            ctx,
            version,
            *downloaded,
            *total,
            *installing,
            pal,
        ),
        ActiveModal::UserMenu { cursor } => help_and_menu::show_user_menu_modal(ctx, cursor, pal),
        ActiveModal::DrivePicker {
            side,
            drives,
            cursor,
        } => drive_picker::show_drive_picker(ctx, *side, drives, cursor, pal),
        ActiveModal::SftpManager(state) => {
            sftp_manager::show_sftp_manager(ctx, state, sftp_sites, sites_dirty, pal)
        }
        ActiveModal::SftpConnecting { endpoint } => {
            sftp_manager::show_sftp_connecting(ctx, endpoint, pal)
        }
        ActiveModal::MkDir { input, needs_focus } => {
            file_ops::show_mkdir_modal(ctx, input, needs_focus, pal)
        }
        ActiveModal::NewFile { input, needs_focus } => {
            file_ops::show_new_file_modal(ctx, input, needs_focus, pal)
        }
        ActiveModal::Copy {
            sources,
            dest_input,
            needs_focus,
        } => file_ops::show_transfer_modal(ctx, false, sources, dest_input, needs_focus, pal),
        ActiveModal::Move {
            sources,
            dest_input,
            needs_focus,
        } => file_ops::show_transfer_modal(ctx, true, sources, dest_input, needs_focus, pal),
        ActiveModal::Rename {
            source,
            new_name,
            needs_focus,
        } => file_ops::show_rename_modal(ctx, source, new_name, needs_focus, pal),
        ActiveModal::Delete {
            targets,
            permanent,
            focus_delete,
        } => file_ops::show_delete_modal(ctx, targets, *permanent, focus_delete, pal),
        ActiveModal::SelectPattern {
            add,
            pattern,
            needs_focus,
        } => file_ops::show_select_pattern_modal(ctx, *add, pattern, needs_focus, pal),
        ActiveModal::Viewer(viewer_state) => viewer_modal::show_viewer_modal(ctx, viewer_state, pal),
        ActiveModal::Error { title, message } => {
            file_ops::show_alert_modal(ctx, title, message, true, pal)
        }
        ActiveModal::QuitConfirm { focus_yes } => file_ops::show_quit_modal(ctx, focus_yes, pal),
    }
}

pub fn show_job_modal(ctx: &Context, job: &ActiveJob, pal: &Palette) -> JobModalOutcome {
    progress::show_progress_modal(ctx, job, pal)
}
