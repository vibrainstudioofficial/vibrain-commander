use crate::action::{Action, PaneSide};
use crate::config::AppConfig;
use crate::fs::drives::list_drives;
use crate::fs::entry::{clean_display_path, format_size_human};
use crate::fs::ops::{
    execute_calc_dir_size, execute_copy_or_move, execute_delete, make_dir, rename_item,
    resolve_transfer_pairs, ConflictDecision, JobEvent, JobKind,
};
use crate::fs::viewer::ViewerContent;
use crate::keymap::collect_pane_actions;
use crate::sftp::ops::{
    execute_sftp_calc_dir_size, execute_sftp_delete, execute_sftp_download, execute_sftp_upload,
};
use crate::sftp::path::{remote_join, remote_parent};
use crate::sftp::{SftpClient, SftpConnectParams};
use crate::state::job::{ActiveJob, PendingConflict};
use crate::state::modal::{ActiveModal, SftpManagerState, ViewerModalState};
use crate::state::pane::PaneState;
use crate::theme::{self, Palette};
use crate::ui::cmdline::show_cmdline;
use crate::ui::fkey_bar::show_fkey_bar;
use crate::ui::menubar::show_menu_bar;
use crate::ui::modals::{show_active_modal, show_job_modal, JobModalOutcome, ModalOutcome};
use crate::ui::pane_view::show_pane;
use crate::updater::{
    check_for_update, execute_silent_update, ReleaseInfo, UpdateCheckOutcome, UpdateInstallEvent,
};
use egui::{CentralPanel, Context, Pos2, Rect, Vec2};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

type SftpConnectResult = Result<(Arc<SftpClient>, String), String>;

struct PendingSftpConnect {
    side: PaneSide,
    rx: mpsc::Receiver<SftpConnectResult>,
}

struct PendingUpdateCheck {
    silent: bool,
    rx: mpsc::Receiver<Result<UpdateCheckOutcome, String>>,
}

struct PendingUpdateInstall {
    rx: mpsc::Receiver<UpdateInstallEvent>,
    cancel_flag: Arc<AtomicBool>,
}

pub struct CommanderApp {
    pub config: AppConfig,
    pub left: PaneState,
    pub right: PaneState,
    pub active_side: PaneSide,
    pub modal: ActiveModal,
    pub active_job: Option<ActiveJob>,
    pending_sftp_connect: Option<PendingSftpConnect>,
    pending_update_check: Option<PendingUpdateCheck>,
    pending_update_install: Option<PendingUpdateInstall>,
    pub available_update: Option<ReleaseInfo>,
    pub logo_texture: Option<egui::TextureHandle>,
    pub cmdline_input: String,
    pub cmd_history: Vec<String>,
    pub cmd_history_idx: Option<usize>,
    pub toast: Option<(String, Instant)>,
    pub allow_close: bool,
}

impl CommanderApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&cc.egui_ctx);

        let config = AppConfig::load();
        theme::apply_google_theme(&cc.egui_ctx, config.classic_mode);
        let fallback_dir = default_start_dir();

        let left_dir = config
            .left_dir
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| fallback_dir.clone());

        let right_dir = config
            .right_dir
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| fallback_dir.clone());

        let left = PaneState::new(left_dir, config.left_sort, config.left_asc, config.show_hidden);
        let right = PaneState::new(
            right_dir,
            config.right_sort,
            config.right_asc,
            config.show_hidden,
        );

        let logo_texture = load_logo_texture(&cc.egui_ctx);

        let mut app = Self {
            config,
            left,
            right,
            active_side: PaneSide::Left,
            modal: ActiveModal::None,
            active_job: None,
            pending_sftp_connect: None,
            pending_update_check: None,
            pending_update_install: None,
            available_update: None,
            logo_texture,
            cmdline_input: String::new(),
            cmd_history: Vec::new(),
            cmd_history_idx: None,
            toast: None,
            allow_close: false,
        };

        if app.config.auto_check_updates {
            app.start_update_check(&cc.egui_ctx, true);
        }

        app
    }

    fn active_pane(&self) -> &PaneState {
        match self.active_side {
            PaneSide::Left => &self.left,
            PaneSide::Right => &self.right,
        }
    }

    fn active_pane_mut(&mut self) -> &mut PaneState {
        match self.active_side {
            PaneSide::Left => &mut self.left,
            PaneSide::Right => &mut self.right,
        }
    }

    fn opposite_pane(&self) -> &PaneState {
        match self.active_side {
            PaneSide::Left => &self.right,
            PaneSide::Right => &self.left,
        }
    }

    fn pane_mut(&mut self, side: PaneSide) -> &mut PaneState {
        match side {
            PaneSide::Left => &mut self.left,
            PaneSide::Right => &mut self.right,
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn current_toast(&mut self) -> Option<&str> {
        if let Some((_, ts)) = &self.toast {
            if ts.elapsed() > Duration::from_secs(5) {
                self.toast = None;
            }
        }
        self.toast.as_ref().map(|(s, _)| s.as_str())
    }

    fn persist_config(&mut self) {
        if !self.left.is_remote() {
            self.config.left_dir = Some(self.left.display_dir());
        }
        if !self.right.is_remote() {
            self.config.right_dir = Some(self.right.display_dir());
        }
        self.config.left_sort = self.left.sort_by;
        self.config.left_asc = self.left.sort_asc;
        self.config.right_sort = self.right.sort_by;
        self.config.right_asc = self.right.sort_asc;
        self.config.save();
    }

    fn start_update_check(&mut self, ctx: &Context, silent: bool) {
        if self.pending_update_check.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let repaint_ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = std::panic::catch_unwind(check_for_update)
                .unwrap_or_else(|_| Err("Unexpected error while checking for updates.".to_string()));
            let _ = tx.send(res);
            repaint_ctx.request_repaint();
        });
        self.pending_update_check = Some(PendingUpdateCheck { silent, rx });
        if !silent {
            self.modal = ActiveModal::UpdateChecking;
        }
    }

    fn poll_update_check(&mut self) {
        let mut completed: Option<(bool, Result<UpdateCheckOutcome, String>)> = None;
        if let Some(ref pending) = self.pending_update_check {
            if let Ok(res) = pending.rx.try_recv() {
                completed = Some((pending.silent, res));
            }
        }

        if let Some((silent, res)) = completed {
            self.pending_update_check = None;
            let was_checking_modal = matches!(self.modal, ActiveModal::UpdateChecking);
            match res {
                Ok(UpdateCheckOutcome::UpdateAvailable(info)) => {
                    let ver = info.version.clone();
                    self.available_update = Some(info.clone());
                    if !silent || was_checking_modal {
                        self.modal = ActiveModal::UpdatePrompt { release: info };
                    } else {
                        self.set_toast(format!("Update {} available — click top bar to install", ver));
                    }
                }
                Ok(UpdateCheckOutcome::UpToDate { current }) => {
                    self.available_update = None;
                    if !silent || was_checking_modal {
                        self.modal = ActiveModal::None;
                        self.set_toast(format!("Vibrain Commander {} is up to date.", current));
                    }
                }
                Err(err) => {
                    if !silent || was_checking_modal {
                        self.modal = ActiveModal::Error {
                            title: "Update Check Failed".to_string(),
                            message: err,
                        };
                    }
                }
            }
        }
    }

    fn start_silent_update(&mut self, ctx: &Context, release: ReleaseInfo) {
        let version = release.version.clone();
        let total = if crate::updater::is_portable_install() && release.portable_size > 0 {
            release.portable_size
        } else {
            release.setup_size
        };
        let (tx, rx) = mpsc::channel();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_clone = Arc::clone(&cancel_flag);
        let repaint_ctx = ctx.clone();

        std::thread::spawn(move || {
            let notify = move || repaint_ctx.request_repaint();
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                execute_silent_update(release, &tx, &cancel_clone, &notify);
            }));
            if res.is_err() {
                let _ = tx.send(UpdateInstallEvent::Failed(
                    "Unexpected error during update download/install.".to_string(),
                ));
                notify();
            }
        });

        self.pending_update_install = Some(PendingUpdateInstall { rx, cancel_flag });
        self.modal = ActiveModal::Updating {
            version,
            downloaded: 0,
            total,
            installing: false,
        };
    }

    fn poll_update_install(&mut self, ctx: &Context) {
        let mut events = Vec::new();
        if let Some(ref pending) = self.pending_update_install {
            while let Ok(ev) = pending.rx.try_recv() {
                events.push(ev);
            }
        }

        for ev in events {
            match ev {
                UpdateInstallEvent::Progress { downloaded, total } => {
                    if let ActiveModal::Updating {
                        downloaded: ref mut d,
                        total: ref mut t,
                        ..
                    } = self.modal
                    {
                        *d = downloaded;
                        *t = total;
                    }
                }
                UpdateInstallEvent::Installing => {
                    if let ActiveModal::Updating {
                        installing: ref mut inst,
                        ..
                    } = self.modal
                    {
                        *inst = true;
                    }
                }
                UpdateInstallEvent::ReadyToExit => {
                    self.pending_update_install = None;
                    self.modal = ActiveModal::None;
                    self.allow_close = true;
                    self.persist_config();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                UpdateInstallEvent::Cancelled => {
                    self.pending_update_install = None;
                    self.modal = ActiveModal::None;
                    self.set_toast("Update cancelled.");
                }
                UpdateInstallEvent::Failed(err) => {
                    self.pending_update_install = None;
                    self.modal = ActiveModal::Error {
                        title: "Auto-Update Failed".to_string(),
                        message: err,
                    };
                }
            }
        }
    }

    fn poll_sftp_connect(&mut self) {
        let mut completed: Option<(PaneSide, SftpConnectResult)> = None;
        if let Some(ref pending) = self.pending_sftp_connect {
            if let Ok(res) = pending.rx.try_recv() {
                completed = Some((pending.side, res));
            }
        }

        if let Some((side, res)) = completed {
            self.pending_sftp_connect = None;
            match res {
                Ok((client, start_dir)) => {
                    let endpoint = client.display_endpoint();
                    self.active_side = side;
                    match self.pane_mut(side).connect_sftp(client, start_dir) {
                        Ok(()) => {
                            self.modal = ActiveModal::None;
                            self.set_toast(format!("Connected SFTP: {}", endpoint));
                        }
                        Err(e) => {
                            self.modal = ActiveModal::Error {
                                title: "SFTP Directory Error".to_string(),
                                message: e,
                            };
                        }
                    }
                }
                Err(err) => {
                    self.modal = ActiveModal::Error {
                        title: "SFTP Connection Failed".to_string(),
                        message: err,
                    };
                }
            }
        }
    }

    fn poll_active_job(&mut self) {
        let mut finished_info: Option<(String, Vec<String>, bool, JobKind)> = None;
        let mut dir_size_update: Option<(PathBuf, u64, usize)> = None;

        if let Some(ref mut job) = self.active_job {
            while let Ok(ev) = job.event_rx.try_recv() {
                match ev {
                    JobEvent::Started {
                        kind,
                        total_files,
                        total_bytes,
                    } => {
                        job.kind = kind;
                        job.total_files = total_files;
                        job.total_bytes = total_bytes;
                    }
                    JobEvent::Progress {
                        current_item,
                        done_files,
                        total_files,
                        done_bytes,
                        total_bytes,
                    } => {
                        job.current_item = current_item;
                        job.done_files = done_files;
                        job.total_files = total_files;
                        job.done_bytes = done_bytes;
                        job.total_bytes = total_bytes;
                    }
                    JobEvent::Conflict {
                        src,
                        dst,
                        src_size,
                        dst_size,
                    } => {
                        job.pending_conflict = Some(PendingConflict {
                            src,
                            dst,
                            src_size,
                            dst_size,
                        });
                    }
                    JobEvent::DirSizeResult { path, bytes, files } => {
                        dir_size_update = Some((path, bytes, files));
                    }
                    JobEvent::Finished {
                        summary,
                        errors,
                        cancelled,
                    } => {
                        finished_info = Some((summary, errors, cancelled, job.kind));
                    }
                }
            }
        }

        if let Some((path, bytes, files)) = dir_size_update {
            self.left.calculated_dir_sizes.insert(path.clone(), bytes);
            self.right.calculated_dir_sizes.insert(path.clone(), bytes);
            let name = path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string());
            self.set_toast(format!(
                "{}: {} ({} files)",
                name,
                format_size_human(bytes),
                files
            ));
        }

        if let Some((summary, errors, cancelled, kind)) = finished_info {
            self.active_job = None;
            if kind != JobKind::CalcDirSize {
                if !cancelled && errors.is_empty() {
                    self.left.selected.clear();
                    self.right.selected.clear();
                }
                self.left.refresh(None);
                self.right.refresh(None);
                if !errors.is_empty() {
                    let msg = format!("{}\n\n{}", summary, errors.join("\n"));
                    self.modal = ActiveModal::Error {
                        title: "Operation Errors".to_string(),
                        message: msg,
                    };
                } else {
                    self.set_toast(summary);
                }
            }
        }
    }

    fn start_sftp_connect(&mut self, ctx: &Context, side: PaneSide, params: SftpConnectParams) {
        let endpoint = format!("{}@{}:{}", params.username, params.host, params.port);
        let (tx, rx) = mpsc::channel();
        let repaint_ctx = ctx.clone();

        std::thread::spawn(move || {
            let res = SftpClient::connect(params);
            let _ = tx.send(res);
            repaint_ctx.request_repaint();
        });

        self.pending_sftp_connect = Some(PendingSftpConnect { side, rx });
        self.modal = ActiveModal::SftpConnecting { endpoint };
    }

    fn spawn_copy_or_move(&mut self, ctx: &Context, is_move: bool, sources: Vec<PathBuf>, dest: String) {
        let src_sftp = self.active_pane().sftp.clone();
        let dst_sftp = self.opposite_pane().sftp.clone();

        let (event_tx, event_rx) = mpsc::channel();
        let (conflict_tx, conflict_rx) = mpsc::channel();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_clone = Arc::clone(&cancel_flag);
        let repaint_ctx = ctx.clone();

        match (src_sftp, dst_sftp) {
            // Local -> Local
            (None, None) => {
                let base_dir = self.active_pane().current_dir.clone();
                let pairs = resolve_transfer_pairs(&sources, Path::new(dest.trim()), &base_dir);
                if pairs.is_empty() {
                    return;
                }
                std::thread::spawn(move || {
                    let notify = move || repaint_ctx.request_repaint();
                    execute_copy_or_move(
                        is_move,
                        pairs,
                        &event_tx,
                        &conflict_rx,
                        &cancel_clone,
                        &notify,
                    );
                });
            }
            // Local -> SFTP (Upload!)
            (None, Some(remote_client)) => {
                let remote_dest = dest.trim().to_string();
                std::thread::spawn(move || {
                    let notify = move || repaint_ctx.request_repaint();
                    execute_sftp_upload(
                        remote_client,
                        is_move,
                        sources,
                        remote_dest,
                        &event_tx,
                        &conflict_rx,
                        &cancel_clone,
                        &notify,
                    );
                });
            }
            // SFTP -> Local (Download!)
            (Some(remote_client), None) => {
                let remote_sources: Vec<String> = sources
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                let local_dest = PathBuf::from(dest.trim());
                std::thread::spawn(move || {
                    let notify = move || repaint_ctx.request_repaint();
                    execute_sftp_download(
                        remote_client,
                        is_move,
                        remote_sources,
                        local_dest,
                        &event_tx,
                        &conflict_rx,
                        &cancel_clone,
                        &notify,
                    );
                });
            }
            // SFTP -> SFTP
            (Some(src_client), Some(dst_client)) => {
                if Arc::ptr_eq(&src_client, &dst_client) && is_move {
                    // Same server Move -> instant remote rename
                    let mut errs = Vec::new();
                    for s in &sources {
                        let s_str = s.to_string_lossy();
                        let name = crate::sftp::path::remote_file_name(&s_str);
                        let new_path = remote_join(dest.trim(), &name);
                        if let Err(e) = src_client.rename(&s_str, &new_path) {
                            errs.push(e);
                        }
                    }
                    self.left.refresh(None);
                    self.right.refresh(None);
                    if !errs.is_empty() {
                        self.modal = ActiveModal::Error {
                            title: "Remote Move Failed".to_string(),
                            message: errs.join("\n"),
                        };
                    } else {
                        self.set_toast("Moved remote item(s).");
                    }
                    return;
                }
                self.modal = ActiveModal::Error {
                    title: "Not Supported Yet".to_string(),
                    message: "Direct copy between two SFTP panels is not supported yet. Download to a local panel first.".to_string(),
                };
                return;
            }
        }

        self.active_job = Some(ActiveJob {
            kind: if is_move { JobKind::Move } else { JobKind::Copy },
            current_item: String::new(),
            done_files: 0,
            total_files: 0,
            done_bytes: 0,
            total_bytes: 0,
            event_rx,
            conflict_tx: Some(conflict_tx),
            cancel_flag,
            pending_conflict: None,
        });
    }

    fn spawn_delete(&mut self, ctx: &Context, targets: Vec<PathBuf>, permanent: bool) {
        if targets.is_empty() {
            return;
        }
        let (event_tx, event_rx) = mpsc::channel();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_clone = Arc::clone(&cancel_flag);
        let repaint_ctx = ctx.clone();

        if let Some(client) = self.active_pane().sftp.clone() {
            let remote_targets: Vec<String> = targets
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            std::thread::spawn(move || {
                let notify = move || repaint_ctx.request_repaint();
                execute_sftp_delete(client, remote_targets, &event_tx, &cancel_clone, &notify);
            });
            self.active_job = Some(ActiveJob {
                kind: JobKind::Delete { permanent: true },
                current_item: String::new(),
                done_files: 0,
                total_files: 0,
                done_bytes: 0,
                total_bytes: 0,
                event_rx,
                conflict_tx: None,
                cancel_flag,
                pending_conflict: None,
            });
            return;
        }

        std::thread::spawn(move || {
            let notify = move || repaint_ctx.request_repaint();
            execute_delete(targets, permanent, &event_tx, &cancel_clone, &notify);
        });

        self.active_job = Some(ActiveJob {
            kind: JobKind::Delete { permanent },
            current_item: String::new(),
            done_files: 0,
            total_files: 0,
            done_bytes: 0,
            total_bytes: 0,
            event_rx,
            conflict_tx: None,
            cancel_flag,
            pending_conflict: None,
        });
    }

    fn spawn_calc_dir_size(&mut self, ctx: &Context, path: PathBuf) {
        let (event_tx, event_rx) = mpsc::channel();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_clone = Arc::clone(&cancel_flag);
        let repaint_ctx = ctx.clone();

        if let Some(client) = self.active_pane().sftp.clone() {
            let rdir = path.to_string_lossy().into_owned();
            std::thread::spawn(move || {
                let notify = move || repaint_ctx.request_repaint();
                execute_sftp_calc_dir_size(client, rdir, &event_tx, &cancel_clone, &notify);
            });
        } else {
            std::thread::spawn(move || {
                let notify = move || repaint_ctx.request_repaint();
                execute_calc_dir_size(path, &event_tx, &cancel_clone, &notify);
            });
        }

        self.active_job = Some(ActiveJob {
            kind: JobKind::CalcDirSize,
            current_item: String::new(),
            done_files: 0,
            total_files: 0,
            done_bytes: 0,
            total_bytes: 0,
            event_rx,
            conflict_tx: None,
            cancel_flag,
            pending_conflict: None,
        });
    }

    fn handle_modal_outcome(&mut self, ctx: &Context, outcome: ModalOutcome) {
        match outcome {
            ModalOutcome::None => {}
            ModalOutcome::Close => {
                self.modal = ActiveModal::None;
            }
            ModalOutcome::ConfirmMkDir(name) => {
                if let Some(client) = self.active_pane().sftp.clone() {
                    let base = self.active_pane().remote_dir.clone();
                    match client.mkdir_all(&base, &name) {
                        Ok(created) => {
                            let first = name.trim().split('/').next().map(|s| s.to_string());
                            self.modal = ActiveModal::None;
                            self.active_pane_mut().refresh(first.as_deref());
                            self.set_toast(format!("Created remote {}", created));
                        }
                        Err(e) => {
                            self.modal = ActiveModal::Error {
                                title: "Remote MkDir Failed".to_string(),
                                message: e,
                            };
                        }
                    }
                    return;
                }

                let base = self.active_pane().current_dir.clone();
                match make_dir(&base, &name) {
                    Ok(created) => {
                        let first_segment = name
                            .trim()
                            .split(['\\', '/'])
                            .next()
                            .map(|s| s.to_string());
                        self.modal = ActiveModal::None;
                        self.active_pane_mut().refresh(first_segment.as_deref());
                        self.set_toast(format!("Created {}", clean_display_path(&created)));
                    }
                    Err(e) => {
                        self.modal = ActiveModal::Error {
                            title: "MkDir Failed".to_string(),
                            message: e.to_string(),
                        };
                    }
                }
            }
            ModalOutcome::ConfirmNewFile(name) => {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    self.modal = ActiveModal::None;
                    return;
                }
                if let Some(client) = self.active_pane().sftp.clone() {
                    let rpath = remote_join(&self.active_pane().remote_dir, trimmed);
                    match client.write_empty_file(&rpath) {
                        Ok(()) => {
                            self.modal = ActiveModal::None;
                            self.active_pane_mut().refresh(Some(trimmed));
                            self.set_toast(format!("Created remote {}", rpath));
                        }
                        Err(e) => {
                            self.modal = ActiveModal::Error {
                                title: "Remote Create File Failed".to_string(),
                                message: e,
                            };
                        }
                    }
                    return;
                }

                let target = self.active_pane().current_dir.join(trimmed);
                if !target.exists() {
                    if let Err(e) = std::fs::write(&target, "") {
                        self.modal = ActiveModal::Error {
                            title: "Create File Failed".to_string(),
                            message: e.to_string(),
                        };
                        return;
                    }
                }
                self.modal = ActiveModal::None;
                self.active_pane_mut().refresh(Some(trimmed));
                self.launch_editor(&target);
            }
            ModalOutcome::ConfirmCopy { sources, dest } => {
                self.modal = ActiveModal::None;
                self.spawn_copy_or_move(ctx, false, sources, dest);
            }
            ModalOutcome::ConfirmMove { sources, dest } => {
                self.modal = ActiveModal::None;
                self.spawn_copy_or_move(ctx, true, sources, dest);
            }
            ModalOutcome::ConfirmRename { source, new_name } => {
                if let Some(client) = self.active_pane().sftp.clone() {
                    let old_str = source.to_string_lossy().into_owned();
                    let parent = remote_parent(&old_str).unwrap_or_else(|| "/".to_string());
                    let new_remote = remote_join(&parent, new_name.trim());
                    match client.rename(&old_str, &new_remote) {
                        Ok(()) => {
                            self.modal = ActiveModal::None;
                            self.active_pane_mut().refresh(Some(new_name.trim()));
                            self.set_toast(format!("Renamed to {}", new_name.trim()));
                        }
                        Err(e) => {
                            self.modal = ActiveModal::Error {
                                title: "Remote Rename Failed".to_string(),
                                message: e,
                            };
                        }
                    }
                    return;
                }

                match rename_item(&source, &new_name) {
                    Ok(_) => {
                        self.modal = ActiveModal::None;
                        self.active_pane_mut().refresh(Some(new_name.trim()));
                        self.set_toast(format!("Renamed to {}", new_name.trim()));
                    }
                    Err(e) => {
                        self.modal = ActiveModal::Error {
                            title: "Rename Failed".to_string(),
                            message: e.to_string(),
                        };
                    }
                }
            }
            ModalOutcome::ConfirmDelete { targets, permanent } => {
                self.modal = ActiveModal::None;
                self.spawn_delete(ctx, targets, permanent);
            }
            ModalOutcome::ConfirmSelectPattern { add, pattern } => {
                self.active_pane_mut().select_by_pattern(&pattern, add);
                self.modal = ActiveModal::None;
            }
            ModalOutcome::PickDrive { side, root } => {
                self.modal = ActiveModal::None;
                self.handle_action(ctx, Action::ChangeDrive(side, root));
            }
            ModalOutcome::StartSftpConnect { side, params } => {
                self.start_sftp_connect(ctx, side, params);
            }
            ModalOutcome::CancelSftpConnect => {
                self.pending_sftp_connect = None;
                self.modal = ActiveModal::None;
                self.set_toast("SFTP connection cancelled.");
            }
            ModalOutcome::StartSilentUpdate(release) => {
                self.start_silent_update(ctx, release);
            }
            ModalOutcome::CancelSilentUpdate => {
                if let Some(ref pending) = self.pending_update_install {
                    pending.cancel_flag.store(true, Ordering::Relaxed);
                }
            }
            ModalOutcome::RunAction(act) => {
                self.modal = ActiveModal::None;
                self.handle_action(ctx, act);
            }
            ModalOutcome::ConfirmQuit => {
                self.modal = ActiveModal::None;
                self.allow_close = true;
                self.persist_config();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn handle_action(&mut self, ctx: &Context, action: Action) {
        match action {
            Action::SwitchPane => {
                self.active_side = self.active_side.other();
            }
            Action::FocusPane(side) => {
                self.active_side = side;
            }
            Action::MoveCursor(delta) => {
                self.active_pane_mut().move_cursor(delta);
            }
            Action::CursorHome => {
                self.active_pane_mut().cursor_home();
            }
            Action::CursorEnd => {
                self.active_pane_mut().cursor_end();
            }
            Action::EnterSelected => {
                let is_remote = self.active_pane().is_remote();
                let entry = self.active_pane().current_entry().cloned();
                if let Some(e) = entry {
                    if e.is_parent {
                        if let Err(err) = self.active_pane_mut().go_parent() {
                            self.modal = ActiveModal::Error {
                                title: "Cannot Open Parent".to_string(),
                                message: err,
                            };
                        }
                    } else if e.is_dir {
                        if is_remote {
                            let target = e.path.to_string_lossy().into_owned();
                            if let Err(err) = self.active_pane_mut().load_remote_dir(target, None) {
                                self.modal = ActiveModal::Error {
                                    title: "Cannot Open Remote Folder".to_string(),
                                    message: err,
                                };
                            }
                        } else if let Err(err) = self.active_pane_mut().load_dir(e.path, None) {
                            self.modal = ActiveModal::Error {
                                title: "Cannot Open Folder".to_string(),
                                message: err,
                            };
                        }
                    } else if is_remote {
                        // On SFTP, pressing Enter on a file opens it in the built-in F3 viewer
                        self.handle_action(ctx, Action::ViewCurrentFile);
                    } else if let Err(err) = open::that_detached(&e.path) {
                        self.modal = ActiveModal::Error {
                            title: "Cannot Open File".to_string(),
                            message: format!("{}: {}", e.name, err),
                        };
                    }
                }
            }
            Action::GoParent => {
                if let Err(err) = self.active_pane_mut().go_parent() {
                    self.modal = ActiveModal::Error {
                        title: "Navigation Error".to_string(),
                        message: err,
                    };
                }
            }
            Action::GoRoot => {
                if let Err(err) = self.active_pane_mut().go_root() {
                    self.modal = ActiveModal::Error {
                        title: "Navigation Error".to_string(),
                        message: err,
                    };
                }
            }
            Action::OpenDrivePicker(side) => {
                let drives = list_drives();
                let cur_dir = match side {
                    PaneSide::Left => self.left.display_dir(),
                    PaneSide::Right => self.right.display_dir(),
                };
                let cur_letter = cur_dir
                    .chars()
                    .next()
                    .map(|c| c.to_ascii_uppercase())
                    .unwrap_or('C');
                let cursor = drives
                    .iter()
                    .position(|d| d.letter == cur_letter)
                    .unwrap_or(0);
                self.modal = ActiveModal::DrivePicker {
                    side,
                    drives,
                    cursor,
                };
            }
            Action::ChangeDrive(side, root) => {
                self.active_side = side;
                if let Err(err) = self.pane_mut(side).load_dir(root, None) {
                    self.modal = ActiveModal::Error {
                        title: "Drive Not Ready".to_string(),
                        message: err,
                    };
                }
            }
            Action::SwapPanels => {
                std::mem::swap(&mut self.left, &mut self.right);
                self.set_toast("Swapped left and right panels.");
            }
            Action::SyncOtherPane => {
                if let Some(client) = self.active_pane().sftp.clone() {
                    let rdir = self.active_pane().remote_dir.clone();
                    let other = self.active_side.other();
                    let _ = self.pane_mut(other).connect_sftp(client, rdir);
                } else {
                    let dir = self.active_pane().current_dir.clone();
                    let other = self.active_side.other();
                    let _ = self.pane_mut(other).load_dir(dir, None);
                }
                self.set_toast("Synced opposite panel.");
            }
            Action::RefreshActive => {
                self.active_pane_mut().refresh(None);
                self.set_toast("Refreshed.");
            }
            Action::SetSort(side, key) => {
                self.pane_mut(side).set_sort(key);
            }
            Action::ToggleHidden => {
                self.config.show_hidden = !self.config.show_hidden;
                self.left.show_hidden = self.config.show_hidden;
                self.right.show_hidden = self.config.show_hidden;
                self.left.rebuild_visible();
                self.right.rebuild_visible();
                self.config.save();
                self.set_toast(if self.config.show_hidden {
                    "Showing hidden & system files."
                } else {
                    "Hiding hidden & system files."
                });
            }
            Action::ToggleHumanSizes => {
                self.config.human_readable_sizes = !self.config.human_readable_sizes;
                self.config.save();
            }
            Action::ToggleTheme => {
                self.config.classic_mode = !self.config.classic_mode;
                theme::apply_google_theme(ctx, self.config.classic_mode);
                self.config.save();
                self.set_toast(if self.config.classic_mode {
                    "Switched to Classic (Norton Commander) Theme"
                } else {
                    "Switched to Light Theme"
                });
            }
            Action::NavigateTo(side, path) => {
                self.active_side = side;
                if let Err(err) = self.pane_mut(side).load_dir(path, None) {
                    self.modal = ActiveModal::Error {
                        title: "Cannot Open Folder".to_string(),
                        message: err,
                    };
                }
            }
            Action::NavigateRemote(side, rpath) => {
                self.active_side = side;
                if let Err(err) = self.pane_mut(side).load_remote_dir(rpath, None) {
                    self.modal = ActiveModal::Error {
                        title: "Cannot Open Remote Folder".to_string(),
                        message: err,
                    };
                }
            }
            Action::OpenSftpManager(side) => {
                let state = SftpManagerState::new(side, &self.config.sftp_sites);
                self.modal = ActiveModal::SftpManager(state);
            }
            Action::DisconnectSftp(side) => {
                self.pane_mut(side).disconnect_sftp();
                self.set_toast("Disconnected from SFTP.");
            }
            Action::StartQuickFilter => {
                self.active_pane_mut().quick_filter_active = true;
            }
            Action::ClearQuickFilter => {
                let p = self.active_pane_mut();
                p.quick_filter.clear();
                p.quick_filter_active = false;
                p.rebuild_visible();
            }
            Action::ToggleSelectCurrent => {
                self.active_pane_mut().toggle_select_current();
            }
            Action::OpenSelectPattern { add } => {
                self.modal = ActiveModal::SelectPattern {
                    add,
                    pattern: "*.*".to_string(),
                    needs_focus: true,
                };
            }
            Action::InvertSelection => {
                self.active_pane_mut().invert_selection();
            }
            Action::SelectAll => {
                self.active_pane_mut().select_all();
            }
            Action::OpenHelp => {
                self.modal = ActiveModal::Help;
            }
            Action::OpenAbout => {
                self.modal = ActiveModal::About;
            }
            Action::CheckForUpdates { silent } => {
                self.start_update_check(ctx, silent);
            }
            Action::OpenUpdateModal => {
                if let Some(rel) = self.available_update.clone() {
                    self.modal = ActiveModal::UpdatePrompt { release: rel };
                } else {
                    self.start_update_check(ctx, false);
                }
            }
            Action::OpenUserMenu => {
                self.modal = ActiveModal::UserMenu { cursor: 0 };
            }
            Action::ViewCurrentFile => {
                let Some(entry) = self.active_pane().current_entry().cloned() else {
                    return;
                };
                if entry.is_dir {
                    self.set_toast("F3 View works on files (use F2 -> Calculate Folder Size for dirs).");
                    return;
                }
                if let Some(client) = self.active_pane().sftp.clone() {
                    let rpath = entry.path.to_string_lossy().into_owned();
                    match client.read_preview(&rpath) {
                        Ok(content) => {
                            self.modal = ActiveModal::Viewer(ViewerModalState::new(content));
                        }
                        Err(e) => {
                            self.modal = ActiveModal::Error {
                                title: "Remote View Failed".to_string(),
                                message: e,
                            };
                        }
                    }
                    return;
                }
                match ViewerContent::load(&entry.path) {
                    Ok(content) => {
                        self.modal = ActiveModal::Viewer(ViewerModalState::new(content));
                    }
                    Err(e) => {
                        self.modal = ActiveModal::Error {
                            title: "View Failed".to_string(),
                            message: format!("{}: {}", entry.name, e),
                        };
                    }
                }
            }
            Action::EditCurrentFile => {
                if self.active_pane().is_remote() {
                    self.set_toast("Download the remote file (F5) first to edit in external editor.");
                    return;
                }
                let Some(entry) = self.active_pane().current_entry().cloned() else {
                    return;
                };
                if entry.is_dir {
                    self.set_toast("F4 Edit works on files.");
                    return;
                }
                self.launch_editor(&entry.path);
            }
            Action::OpenNewFileDialog => {
                self.modal = ActiveModal::NewFile {
                    input: String::new(),
                    needs_focus: true,
                };
            }
            Action::OpenCopyDialog => {
                let sources = self.active_pane().target_paths();
                if sources.is_empty() {
                    self.set_toast("Nothing selected to copy.");
                    return;
                }
                let dest = self.opposite_pane().display_dir();
                self.modal = ActiveModal::Copy {
                    sources,
                    dest_input: dest,
                    needs_focus: true,
                };
            }
            Action::OpenMoveDialog => {
                let sources = self.active_pane().target_paths();
                if sources.is_empty() {
                    self.set_toast("Nothing selected to move.");
                    return;
                }
                let dest = self.opposite_pane().display_dir();
                self.modal = ActiveModal::Move {
                    sources,
                    dest_input: dest,
                    needs_focus: true,
                };
            }
            Action::OpenQuickRenameDialog => {
                let Some(entry) = self.active_pane().current_entry().cloned() else {
                    return;
                };
                if entry.is_parent {
                    return;
                }
                self.modal = ActiveModal::Rename {
                    source: entry.path,
                    new_name: entry.name,
                    needs_focus: true,
                };
            }
            Action::OpenMkDirDialog => {
                self.modal = ActiveModal::MkDir {
                    input: String::new(),
                    needs_focus: true,
                };
            }
            Action::OpenDeleteDialog { permanent } => {
                let targets = self.active_pane().target_paths();
                if targets.is_empty() {
                    self.set_toast("Nothing selected to delete.");
                    return;
                }
                let eff_permanent = permanent || self.active_pane().is_remote();
                self.modal = ActiveModal::Delete {
                    targets,
                    permanent: eff_permanent,
                    focus_delete: !eff_permanent,
                };
            }
            Action::ToggleMenuBarFocus => {
                self.modal = ActiveModal::UserMenu { cursor: 0 };
            }
            Action::RequestQuit => {
                if self.config.confirm_quit || self.active_job.is_some() {
                    self.modal = ActiveModal::QuitConfirm { focus_yes: true };
                } else {
                    self.allow_close = true;
                    self.persist_config();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Action::OpenTerminalHere => {
                let dir = self.active_pane().current_dir.clone();
                self.launch_terminal(&dir);
            }
            Action::CopyPathToClipboard => {
                let target_path = if self.active_pane().is_remote() {
                    self.active_pane()
                        .current_entry()
                        .map(|e| {
                            if e.is_parent {
                                self.active_pane().remote_dir.clone()
                            } else {
                                e.path.to_string_lossy().into_owned()
                            }
                        })
                        .unwrap_or_else(|| self.active_pane().remote_dir.clone())
                } else {
                    self.active_pane()
                        .current_entry()
                        .map(|e| {
                            if e.is_parent {
                                self.active_pane().display_dir()
                            } else {
                                clean_display_path(&e.path)
                            }
                        })
                        .unwrap_or_else(|| self.active_pane().display_dir())
                };

                match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(target_path.clone())) {
                    Ok(()) => self.set_toast(format!("Copied: {}", target_path)),
                    Err(e) => self.set_toast(format!("Clipboard error: {}", e)),
                }
            }
            Action::CalcCurrentDirSize => {
                let Some(entry) = self.active_pane().current_entry().cloned() else {
                    return;
                };
                if !entry.is_dir || entry.is_parent {
                    self.set_toast("Place cursor on a folder to calculate size.");
                    return;
                }
                self.spawn_calc_dir_size(ctx, entry.path);
            }
            Action::InsertFileNameToCmdLine { full_path } => {
                if let Some(entry) = self.active_pane().current_entry() {
                    if !entry.is_parent {
                        let text = if full_path {
                            if self.active_pane().is_remote() {
                                entry.path.to_string_lossy().into_owned()
                            } else {
                                clean_display_path(&entry.path)
                            }
                        } else {
                            entry.name.clone()
                        };
                        let quoted = if text.contains(' ') {
                            format!("\"{}\"", text)
                        } else {
                            text
                        };
                        if !self.cmdline_input.is_empty() && !self.cmdline_input.ends_with(' ') {
                            self.cmdline_input.push(' ');
                        }
                        self.cmdline_input.push_str(&quoted);
                    }
                }
            }
            Action::ExecuteCommandLine => {
                let cmd = self.cmdline_input.trim().to_string();
                if cmd.is_empty() {
                    return;
                }
                self.cmd_history.push(cmd.clone());
                self.cmd_history_idx = None;
                self.cmdline_input.clear();
                self.run_cmdline(&cmd);
            }
        }
    }

    fn launch_editor(&mut self, path: &Path) {
        let editor = self.config.editor.clone();
        match Command::new(&editor).arg(path).spawn() {
            Ok(_) => self.set_toast(format!("Opened in {}", editor)),
            Err(e) => {
                self.modal = ActiveModal::Error {
                    title: "Editor Launch Failed".to_string(),
                    message: format!("Could not run '{}': {}", editor, e),
                };
            }
        }
    }

    fn launch_terminal(&mut self, dir: &Path) {
        #[cfg(windows)]
        {
            if Command::new("wt.exe")
                .args(["-d", &dir.to_string_lossy()])
                .spawn()
                .is_ok()
            {
                self.set_toast("Launched Windows Terminal.");
                return;
            }
            if Command::new("cmd.exe")
                .args(["/C", "start", "powershell.exe", "-NoExit"])
                .current_dir(dir)
                .spawn()
                .is_ok()
            {
                self.set_toast("Launched PowerShell.");
                return;
            }
        }
        self.set_toast("Could not launch terminal.");
    }

    fn run_cmdline(&mut self, cmd: &str) {
        if let Some(rest) = cmd.strip_prefix("cd ").or_else(|| cmd.strip_prefix("CD ")) {
            let target = rest.trim().trim_matches('"');
            if self.active_pane().is_remote() {
                let new_rpath = remote_join(&self.active_pane().remote_dir, target);
                if let Err(e) = self.active_pane_mut().load_remote_dir(new_rpath, None) {
                    self.modal = ActiveModal::Error {
                        title: "Remote cd failed".to_string(),
                        message: e,
                    };
                }
                return;
            }
            let new_path = if target == ".." {
                self.active_pane()
                    .current_dir
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| self.active_pane().current_dir.clone())
            } else {
                let p = PathBuf::from(target);
                if p.is_absolute() {
                    p
                } else {
                    self.active_pane().current_dir.join(p)
                }
            };
            if let Err(e) = self.active_pane_mut().load_dir(new_path, None) {
                self.modal = ActiveModal::Error {
                    title: "cd failed".to_string(),
                    message: e,
                };
            }
            return;
        }

        let dir = self.active_pane().current_dir.clone();
        #[cfg(windows)]
        {
            let res = Command::new("cmd.exe")
                .args(["/C", "start", "cmd.exe", "/K", cmd])
                .current_dir(&dir)
                .spawn();
            match res {
                Ok(_) => self.set_toast(format!("Executed: {}", cmd)),
                Err(e) => {
                    self.modal = ActiveModal::Error {
                        title: "Command Failed".to_string(),
                        message: e.to_string(),
                    };
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = Command::new("sh").args(["-c", cmd]).current_dir(&dir).spawn();
        }
    }
}

impl eframe::App for CommanderApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll_sftp_connect();
        self.poll_update_check();
        self.poll_update_install(ctx);
        self.poll_active_job();

        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if matches!(self.modal, ActiveModal::QuitConfirm { .. }) {
                self.allow_close = true;
                self.persist_config();
            } else if self.config.confirm_quit || self.active_job.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.modal = ActiveModal::QuitConfirm { focus_yes: true };
            } else {
                self.persist_config();
            }
        }

        let mut actions: Vec<Action> = Vec::new();
        let pal = Palette::for_mode(self.config.classic_mode);
        let any_sftp = self.left.is_remote() || self.right.is_remote();

        // 1. Top App Bar
        let avail_ver = self
            .available_update
            .as_ref()
            .map(|r| r.version.as_str());
        show_menu_bar(
            ctx,
            &mut self.config,
            self.active_side,
            any_sftp,
            avail_ver,
            self.logo_texture.as_ref(),
            &pal,
            &mut actions,
        );

        // 2. Bottom Action Dock (F1..F10)
        show_fkey_bar(ctx, &pal, &mut actions);

        // 3. Command Bar directly above Action Dock
        let active_dir_display = self.active_pane().display_dir();
        let toast_str = self.current_toast().map(|s| s.to_string());
        let cmd_res = show_cmdline(
            ctx,
            &active_dir_display,
            &mut self.cmdline_input,
            &self.cmd_history,
            &mut self.cmd_history_idx,
            toast_str.as_deref(),
            &pal,
            &mut actions,
        );

        // 4. Central Dual-Pane Area
        let mut any_filter_focused = false;
        let human = self.config.human_readable_sizes;
        let active_side = self.active_side;

        CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(pal.canvas_bg)
                    .inner_margin(egui::Margin::symmetric(6.0, 2.0)),
            )
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                let half_w = (rect.width() / 2.0).floor();

                let left_rect = Rect::from_min_size(rect.min, Vec2::new(half_w, rect.height()));
                let right_rect = Rect::from_min_size(
                    Pos2::new(rect.left() + half_w, rect.top()),
                    Vec2::new(rect.width() - half_w, rect.height()),
                );

                let mut left_ui = ui.new_child(egui::UiBuilder::new().max_rect(left_rect));
                let l_res = show_pane(
                    &mut left_ui,
                    PaneSide::Left,
                    &mut self.left,
                    active_side == PaneSide::Left,
                    human,
                    &pal,
                    &mut actions,
                );
                any_filter_focused |= l_res.filter_focused;

                let mut right_ui = ui.new_child(egui::UiBuilder::new().max_rect(right_rect));
                let r_res = show_pane(
                    &mut right_ui,
                    PaneSide::Right,
                    &mut self.right,
                    active_side == PaneSide::Right,
                    human,
                    &pal,
                    &mut actions,
                );
                any_filter_focused |= r_res.filter_focused;
            });

        // 5. Render Active Background Job Progress / Conflict Modal
        if let Some(ref mut job) = self.active_job {
            match show_job_modal(ctx, job, &pal) {
                JobModalOutcome::None => {}
                JobModalOutcome::CancelJob => {
                    job.cancel_flag.store(true, Ordering::Relaxed);
                    if let Some(ref tx) = job.conflict_tx {
                        let _ = tx.send(ConflictDecision::Cancel);
                    }
                    job.pending_conflict = None;
                }
                JobModalOutcome::ConflictResponse(dec) => {
                    if let Some(ref tx) = job.conflict_tx {
                        let _ = tx.send(dec);
                    }
                    job.pending_conflict = None;
                }
            }
        } else if self.modal.is_open() {
            // 6. Render Active Modal Dialog
            let mut sites_dirty = false;
            let outcome = show_active_modal(
                ctx,
                &mut self.modal,
                &mut self.config.sftp_sites,
                &mut sites_dirty,
                self.logo_texture.as_ref(),
                &pal,
            );
            if sites_dirty {
                self.config.save();
                self.set_toast("Saved SFTP sites.");
            }
            self.handle_modal_outcome(ctx, outcome);
        } else if !cmd_res.focused && !any_filter_focused && !ctx.wants_keyboard_input() {
            // 7. Process Global Dual-Pane Keyboard Shortcuts
            let key_actions = collect_pane_actions(
                ctx,
                self.active_side,
                self.cmdline_input.is_empty(),
                self.active_pane().quick_filter_active || !self.active_pane().quick_filter.is_empty(),
            );
            actions.extend(key_actions);
        }

        for act in actions {
            self.handle_action(ctx, act);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(c) = self.left.sftp.take() {
            c.disconnect();
        }
        if let Some(c) = self.right.sftp.take() {
            c.disconnect();
        }
        self.persist_config();
    }
}

fn load_logo_texture(ctx: &Context) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(crate::LOGO_PNG_BYTES)
        .ok()?
        .to_rgba8();
    let (w, h) = img.dimensions();
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img);
    Some(ctx.load_texture("vibrain_logo", color_img, egui::TextureOptions::LINEAR))
}

fn default_start_dir() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.is_dir() {
            return cwd;
        }
    }
    if let Some(user_dirs) = directories::UserDirs::new() {
        return user_dirs.home_dir().to_path_buf();
    }
    #[cfg(windows)]
    {
        PathBuf::from(r"C:\")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/")
    }
}
