use crate::fs::ops::{ConflictDecision, JobEvent, JobKind};
use crate::sftp::client::SftpClient;
use crate::sftp::path::{remote_file_name, remote_join, remote_normalize};
use russh_sftp::client::SftpSession;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use walkdir::WalkDir;

const CHUNK_SIZE: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConflictPolicy {
    Ask,
    OverwriteAll,
    SkipAll,
}

#[allow(clippy::too_many_arguments)]
fn ask_conflict(
    src: PathBuf,
    dst: PathBuf,
    src_size: u64,
    dst_size: u64,
    policy: &mut ConflictPolicy,
    event_tx: &mpsc::Sender<JobEvent>,
    conflict_rx: &mpsc::Receiver<ConflictDecision>,
    cancel_flag: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) -> ConflictDecision {
    match *policy {
        ConflictPolicy::OverwriteAll => ConflictDecision::Overwrite,
        ConflictPolicy::SkipAll => ConflictDecision::Skip,
        ConflictPolicy::Ask => {
            let _ = event_tx.send(JobEvent::Conflict {
                src,
                dst,
                src_size,
                dst_size,
            });
            notify_ui();
            match conflict_rx.recv() {
                Ok(ConflictDecision::Overwrite) => ConflictDecision::Overwrite,
                Ok(ConflictDecision::OverwriteAll) => {
                    *policy = ConflictPolicy::OverwriteAll;
                    ConflictDecision::Overwrite
                }
                Ok(ConflictDecision::Skip) => ConflictDecision::Skip,
                Ok(ConflictDecision::SkipAll) => {
                    *policy = ConflictPolicy::SkipAll;
                    ConflictDecision::Skip
                }
                Ok(ConflictDecision::Cancel) | Err(_) => {
                    cancel_flag.store(true, Ordering::Relaxed);
                    ConflictDecision::Cancel
                }
            }
        }
    }
}

async fn ensure_remote_dir(session: &SftpSession, remote_dir: &str) -> Result<(), String> {
    let norm = remote_normalize(remote_dir);
    let mut acc = String::new();
    for seg in norm.trim_start_matches('/').split('/') {
        if seg.is_empty() {
            continue;
        }
        acc.push('/');
        acc.push_str(seg);
        if !session.try_exists(acc.as_str()).await.unwrap_or(false) {
            session
                .create_dir(acc.as_str())
                .await
                .map_err(|e| format!("mkdir {}: {}", acc, e))?;
        }
    }
    Ok(())
}

/// Upload local files/folders to a remote SFTP directory.
#[allow(clippy::too_many_arguments)]
pub fn execute_sftp_upload(
    client: Arc<SftpClient>,
    is_move: bool,
    local_sources: Vec<PathBuf>,
    remote_dest_dir: String,
    event_tx: &mpsc::Sender<JobEvent>,
    conflict_rx: &mpsc::Receiver<ConflictDecision>,
    cancel_flag: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) {
    let kind = if is_move { JobKind::Move } else { JobKind::Copy };

    // Pre-scan local sources
    let mut total_files = 0usize;
    let mut total_bytes = 0u64;
    for src in &local_sources {
        if src.is_dir() {
            for e in WalkDir::new(src).into_iter().flatten() {
                if e.file_type().is_file() {
                    total_files += 1;
                    total_bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
                }
            }
        } else if src.is_file() {
            total_files += 1;
            total_bytes += fs::metadata(src).map(|m| m.len()).unwrap_or(0);
        }
    }
    let total_files = total_files.max(1);

    let _ = event_tx.send(JobEvent::Started {
        kind,
        total_files,
        total_bytes,
    });
    notify_ui();

    let session = Arc::clone(&client.session);
    let dest_root = remote_normalize(&remote_dest_dir);

    let (done_files, errors) = client.rt().block_on(async move {
        let mut done_files = 0usize;
        let mut done_bytes = 0u64;
        let mut errors = Vec::new();
        let mut policy = ConflictPolicy::Ask;
        let mut last_emit = Instant::now() - Duration::from_secs(1);

        if let Err(e) = ensure_remote_dir(&session, &dest_root).await {
            errors.push(e);
            return (done_files, errors);
        }

        for src in &local_sources {
            if cancel_flag.load(Ordering::Relaxed) {
                break;
            }
            let base_name = src
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if base_name.is_empty() {
                continue;
            }

            if src.is_dir() {
                let target_root = remote_join(&dest_root, &base_name);
                if let Err(e) = ensure_remote_dir(&session, &target_root).await {
                    errors.push(e);
                    continue;
                }
                let mut had_err = false;
                let mut had_skip = false;

                for entry in WalkDir::new(src).into_iter() {
                    if cancel_flag.load(Ordering::Relaxed) {
                        break;
                    }
                    let entry = match entry {
                        Ok(e) => e,
                        Err(e) => {
                            errors.push(e.to_string());
                            had_err = true;
                            continue;
                        }
                    };
                    let Ok(rel) = entry.path().strip_prefix(src) else {
                        continue;
                    };
                    if rel.as_os_str().is_empty() {
                        continue;
                    }
                    let rel_posix = rel.to_string_lossy().replace('\\', "/");
                    let remote_target = remote_join(&target_root, &rel_posix);

                    if entry.file_type().is_dir() {
                        if let Err(e) = ensure_remote_dir(&session, &remote_target).await {
                            errors.push(e);
                            had_err = true;
                        }
                    } else {
                        match upload_single_file(
                            &session,
                            entry.path(),
                            &remote_target,
                            &mut policy,
                            &mut done_bytes,
                            done_files,
                            total_files,
                            total_bytes,
                            &mut last_emit,
                            event_tx,
                            conflict_rx,
                            cancel_flag,
                            notify_ui,
                        )
                        .await
                        {
                            Ok(TransferOutcome::Done) => {
                                done_files += 1;
                                if is_move {
                                    let _ = fs::remove_file(entry.path());
                                }
                            }
                            Ok(TransferOutcome::Skipped) => {
                                done_files += 1;
                                had_skip = true;
                            }
                            Ok(TransferOutcome::Cancelled) => break,
                            Err(e) => {
                                errors.push(e);
                                had_err = true;
                            }
                        }
                    }
                }

                if is_move && !cancel_flag.load(Ordering::Relaxed) && !had_err && !had_skip {
                    if let Err(e) = fs::remove_dir_all(src) {
                        errors.push(format!("Cleanup {}: {}", src.display(), e));
                    }
                }
            } else {
                let remote_target = remote_join(&dest_root, &base_name);
                match upload_single_file(
                    &session,
                    src,
                    &remote_target,
                    &mut policy,
                    &mut done_bytes,
                    done_files,
                    total_files,
                    total_bytes,
                    &mut last_emit,
                    event_tx,
                    conflict_rx,
                    cancel_flag,
                    notify_ui,
                )
                .await
                {
                    Ok(TransferOutcome::Done) => {
                        done_files += 1;
                        if is_move {
                            let _ = fs::remove_file(src);
                        }
                    }
                    Ok(TransferOutcome::Skipped) => done_files += 1,
                    Ok(TransferOutcome::Cancelled) => break,
                    Err(e) => errors.push(e),
                }
            }
        }

        (done_files, errors)
    });

    let cancelled = cancel_flag.load(Ordering::Relaxed);
    let summary = if cancelled {
        format!("Upload cancelled ({}/{} files).", done_files, total_files)
    } else if errors.is_empty() {
        format!("Uploaded {} file(s) via SFTP.", done_files)
    } else {
        format!("Upload finished with {} error(s).", errors.len())
    };
    let _ = event_tx.send(JobEvent::Finished {
        summary,
        errors,
        cancelled,
    });
    notify_ui();
}

enum TransferOutcome {
    Done,
    Skipped,
    Cancelled,
}

#[allow(clippy::too_many_arguments)]
async fn upload_single_file(
    session: &SftpSession,
    local_src: &Path,
    remote_dst: &str,
    policy: &mut ConflictPolicy,
    done_bytes: &mut u64,
    done_files: usize,
    total_files: usize,
    total_bytes: u64,
    last_emit: &mut Instant,
    event_tx: &mpsc::Sender<JobEvent>,
    conflict_rx: &mpsc::Receiver<ConflictDecision>,
    cancel_flag: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) -> Result<TransferOutcome, String> {
    if let Ok(dst_meta) = session.metadata(remote_dst).await {
        let src_size = fs::metadata(local_src).map(|m| m.len()).unwrap_or(0);
        match ask_conflict(
            local_src.to_path_buf(),
            PathBuf::from(remote_dst),
            src_size,
            dst_meta.len(),
            policy,
            event_tx,
            conflict_rx,
            cancel_flag,
            notify_ui,
        ) {
            ConflictDecision::Overwrite | ConflictDecision::OverwriteAll => {}
            ConflictDecision::Skip | ConflictDecision::SkipAll => {
                return Ok(TransferOutcome::Skipped)
            }
            ConflictDecision::Cancel => return Ok(TransferOutcome::Cancelled),
        }
    }

    let mut reader = File::open(local_src)
        .map_err(|e| format!("Open local {}: {}", local_src.display(), e))?;
    let mut writer = session
        .create(remote_dst)
        .await
        .map_err(|e| format!("Create remote {}: {}", remote_dst, e))?;

    let mut buf = vec![0u8; CHUNK_SIZE];
    let item_name = local_src
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| local_src.display().to_string());

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = writer.close().await;
            let _ = session.remove_file(remote_dst).await;
            return Ok(TransferOutcome::Cancelled);
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Read {}: {}", local_src.display(), e))?;
        if n == 0 {
            break;
        }
        writer
            .write_all(&buf[..n])
            .await
            .map_err(|e| format!("Write remote {}: {}", remote_dst, e))?;
        *done_bytes += n as u64;

        if last_emit.elapsed() >= Duration::from_millis(50) {
            *last_emit = Instant::now();
            let _ = event_tx.send(JobEvent::Progress {
                current_item: format!("↑ {}", item_name),
                done_files,
                total_files,
                done_bytes: *done_bytes,
                total_bytes,
            });
            notify_ui();
        }
    }

    writer
        .close()
        .await
        .map_err(|e| format!("Close remote {}: {}", remote_dst, e))?;
    Ok(TransferOutcome::Done)
}

/// Recursively enumerate remote files for download / delete / size calculation.
async fn collect_remote_tree(
    session: &SftpSession,
    remote_path: &str,
    files_out: &mut Vec<(String, u64)>,
    dirs_out: &mut Vec<String>,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<(), String> {
    if cancel_flag.load(Ordering::Relaxed) {
        return Ok(());
    }
    let meta = session
        .metadata(remote_path)
        .await
        .map_err(|e| format!("stat {}: {}", remote_path, e))?;

    if meta.file_type().is_dir() {
        dirs_out.push(remote_path.to_string());
        let rd = session
            .read_dir(remote_path)
            .await
            .map_err(|e| format!("readdir {}: {}", remote_path, e))?;
        let mut children = Vec::new();
        for entry in rd {
            let name = entry.file_name();
            if name == "." || name == ".." {
                continue;
            }
            children.push(remote_join(remote_path, &name));
        }
        for child in children {
            Box::pin(collect_remote_tree(
                session,
                &child,
                files_out,
                dirs_out,
                cancel_flag,
            ))
            .await?;
        }
    } else {
        files_out.push((remote_path.to_string(), meta.len()));
    }
    Ok(())
}

/// Download remote SFTP files/folders to a local directory.
#[allow(clippy::too_many_arguments)]
pub fn execute_sftp_download(
    client: Arc<SftpClient>,
    is_move: bool,
    remote_sources: Vec<String>,
    local_dest_dir: PathBuf,
    event_tx: &mpsc::Sender<JobEvent>,
    conflict_rx: &mpsc::Receiver<ConflictDecision>,
    cancel_flag: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) {
    let kind = if is_move { JobKind::Move } else { JobKind::Copy };
    let session = Arc::clone(&client.session);

    let (done_files, total_files, errors) = client.rt().block_on(async move {
        let mut errors = Vec::new();
        let mut file_tasks: Vec<(String, PathBuf, u64)> = Vec::new();
        let mut remote_dirs_to_cleanup: Vec<String> = Vec::new();

        for rsrc in &remote_sources {
            if cancel_flag.load(Ordering::Relaxed) {
                break;
            }
            let rsrc_norm = remote_normalize(rsrc);
            let top_name = remote_file_name(&rsrc_norm);
            let mut sub_files = Vec::new();
            let mut sub_dirs = Vec::new();
            if let Err(e) =
                collect_remote_tree(&session, &rsrc_norm, &mut sub_files, &mut sub_dirs, cancel_flag)
                    .await
            {
                errors.push(e);
                continue;
            }

            if sub_dirs.is_empty() {
                // Single file: support explicit target filename when downloading 1 file to a non-dir path
                let explicit_file_target = remote_sources.len() == 1
                    && !local_dest_dir.is_dir()
                    && !local_dest_dir
                        .to_string_lossy()
                        .ends_with(['\\', '/']);
                for (rf, sz) in sub_files {
                    let local_target = if explicit_file_target {
                        local_dest_dir.clone()
                    } else {
                        local_dest_dir.join(&top_name)
                    };
                    file_tasks.push((rf, local_target, sz));
                }
            } else {
                // Directory tree
                for rd in &sub_dirs {
                    let rel = rd
                        .strip_prefix(&rsrc_norm)
                        .unwrap_or("")
                        .trim_start_matches('/');
                    let local_d = if rel.is_empty() {
                        local_dest_dir.join(&top_name)
                    } else {
                        local_dest_dir.join(&top_name).join(rel)
                    };
                    let _ = fs::create_dir_all(&local_d);
                }
                for (rf, sz) in sub_files {
                    let rel = rf
                        .strip_prefix(&rsrc_norm)
                        .unwrap_or("")
                        .trim_start_matches('/');
                    let local_target = local_dest_dir.join(&top_name).join(rel);
                    file_tasks.push((rf, local_target, sz));
                }
                remote_dirs_to_cleanup.extend(sub_dirs);
            }
        }

        let total_files = file_tasks.len().max(1);
        let total_bytes: u64 = file_tasks.iter().map(|(_, _, s)| *s).sum();
        let _ = event_tx.send(JobEvent::Started {
            kind,
            total_files,
            total_bytes,
        });
        notify_ui();

        let mut done_files = 0usize;
        let mut done_bytes = 0u64;
        let mut policy = ConflictPolicy::Ask;
        let mut last_emit = Instant::now() - Duration::from_secs(1);
        let mut any_skip = false;

        for (rsrc, ldst, src_size) in &file_tasks {
            if cancel_flag.load(Ordering::Relaxed) {
                break;
            }
            if ldst.exists() {
                let dst_size = fs::metadata(ldst).map(|m| m.len()).unwrap_or(0);
                match ask_conflict(
                    PathBuf::from(rsrc),
                    ldst.clone(),
                    *src_size,
                    dst_size,
                    &mut policy,
                    event_tx,
                    conflict_rx,
                    cancel_flag,
                    notify_ui,
                ) {
                    ConflictDecision::Overwrite | ConflictDecision::OverwriteAll => {}
                    ConflictDecision::Skip | ConflictDecision::SkipAll => {
                        done_files += 1;
                        any_skip = true;
                        continue;
                    }
                    ConflictDecision::Cancel => break,
                }
            }

            if let Some(parent) = ldst.parent() {
                let _ = fs::create_dir_all(parent);
            }

            let mut reader = match session.open(rsrc.as_str()).await {
                Ok(f) => f,
                Err(e) => {
                    errors.push(format!("Open remote {}: {}", rsrc, e));
                    continue;
                }
            };
            let mut writer = match File::create(ldst) {
                Ok(f) => f,
                Err(e) => {
                    let _ = reader.close().await;
                    errors.push(format!("Create local {}: {}", ldst.display(), e));
                    continue;
                }
            };

            let mut buf = vec![0u8; CHUNK_SIZE];
            let item_name = remote_file_name(rsrc);
            let mut failed = false;
            let mut cancelled_here = false;

            loop {
                if cancel_flag.load(Ordering::Relaxed) {
                    cancelled_here = true;
                    failed = true;
                    break;
                }
                match reader.read(&mut buf).await {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Err(e) = writer.write_all(&buf[..n]) {
                            errors.push(format!("Write {}: {}", ldst.display(), e));
                            failed = true;
                            break;
                        }
                        done_bytes += n as u64;
                        if last_emit.elapsed() >= Duration::from_millis(50) {
                            last_emit = Instant::now();
                            let _ = event_tx.send(JobEvent::Progress {
                                current_item: format!("↓ {}", item_name),
                                done_files,
                                total_files,
                                done_bytes,
                                total_bytes,
                            });
                            notify_ui();
                        }
                    }
                    Err(e) => {
                        errors.push(format!("Read remote {}: {}", rsrc, e));
                        failed = true;
                        break;
                    }
                }
            }

            let _ = reader.close().await;
            if cancelled_here {
                drop(writer);
                let _ = fs::remove_file(ldst);
            } else if !failed {
                let _ = writer.flush();
                done_files += 1;
                if is_move {
                    let _ = session.remove_file(rsrc.as_str()).await;
                }
            }
        }

        if is_move && !cancel_flag.load(Ordering::Relaxed) && errors.is_empty() && !any_skip {
            for rd in remote_dirs_to_cleanup.into_iter().rev() {
                let _ = session.remove_dir(rd.as_str()).await;
            }
        }

        (done_files, total_files, errors)
    });

    let cancelled = cancel_flag.load(Ordering::Relaxed);
    let summary = if cancelled {
        format!("Download cancelled ({}/{} files).", done_files, total_files)
    } else if errors.is_empty() {
        format!("Downloaded {} file(s) via SFTP.", done_files)
    } else {
        format!("Download finished with {} error(s).", errors.len())
    };
    let _ = event_tx.send(JobEvent::Finished {
        summary,
        errors,
        cancelled,
    });
    notify_ui();
}

/// Delete remote SFTP files/directories recursively.
pub fn execute_sftp_delete(
    client: Arc<SftpClient>,
    remote_targets: Vec<String>,
    event_tx: &mpsc::Sender<JobEvent>,
    cancel_flag: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) {
    let session = Arc::clone(&client.session);

    let (done_count, errors) = client.rt().block_on(async move {
        let mut files = Vec::new();
        let mut dirs = Vec::new();
        let mut errors = Vec::new();

        for t in &remote_targets {
            if cancel_flag.load(Ordering::Relaxed) {
                break;
            }
            if let Err(e) =
                collect_remote_tree(&session, &remote_normalize(t), &mut files, &mut dirs, cancel_flag)
                    .await
            {
                errors.push(e);
            }
        }

        let total = (files.len() + dirs.len()).max(1);
        let _ = event_tx.send(JobEvent::Started {
            kind: JobKind::Delete { permanent: true },
            total_files: total,
            total_bytes: 0,
        });
        notify_ui();

        let mut done = 0usize;
        for (rf, _) in files {
            if cancel_flag.load(Ordering::Relaxed) {
                break;
            }
            let _ = event_tx.send(JobEvent::Progress {
                current_item: rf.clone(),
                done_files: done,
                total_files: total,
                done_bytes: done as u64,
                total_bytes: total as u64,
            });
            notify_ui();
            if let Err(e) = session.remove_file(rf.as_str()).await {
                errors.push(format!("{}: {}", rf, e));
            }
            done += 1;
        }

        // Remove directories deepest-first
        for rd in dirs.into_iter().rev() {
            if cancel_flag.load(Ordering::Relaxed) {
                break;
            }
            if let Err(e) = session.remove_dir(rd.as_str()).await {
                errors.push(format!("{}: {}", rd, e));
            }
            done += 1;
        }

        (done, errors)
    });

    let cancelled = cancel_flag.load(Ordering::Relaxed);
    let summary = if cancelled {
        format!("Remote delete cancelled ({} deleted).", done_count)
    } else if errors.is_empty() {
        format!("Deleted {} remote item(s).", done_count)
    } else {
        format!("Remote delete finished with {} error(s).", errors.len())
    };
    let _ = event_tx.send(JobEvent::Finished {
        summary,
        errors,
        cancelled,
    });
    notify_ui();
}

/// Calculate recursive remote directory size via SFTP.
pub fn execute_sftp_calc_dir_size(
    client: Arc<SftpClient>,
    remote_dir: String,
    event_tx: &mpsc::Sender<JobEvent>,
    cancel_flag: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) {
    let _ = event_tx.send(JobEvent::Started {
        kind: JobKind::CalcDirSize,
        total_files: 0,
        total_bytes: 0,
    });
    notify_ui();

    let session = Arc::clone(&client.session);
    let norm = remote_normalize(&remote_dir);
    let (bytes, files, errors) = client.rt().block_on(async move {
        let mut file_list = Vec::new();
        let mut dir_list = Vec::new();
        let mut errors = Vec::new();
        if let Err(e) =
            collect_remote_tree(&session, &norm, &mut file_list, &mut dir_list, cancel_flag).await
        {
            errors.push(e);
        }
        let total_bytes: u64 = file_list.iter().map(|(_, s)| *s).sum();
        (total_bytes, file_list.len(), errors)
    });

    let cancelled = cancel_flag.load(Ordering::Relaxed);
    if !cancelled && errors.is_empty() {
        let _ = event_tx.send(JobEvent::DirSizeResult {
            path: PathBuf::from(&remote_dir),
            bytes,
            files,
        });
    }
    let _ = event_tx.send(JobEvent::Finished {
        summary: format!("Calculated remote size for {}", remote_dir),
        errors,
        cancelled,
    });
    notify_ui();
}
