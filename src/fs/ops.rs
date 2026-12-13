use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use walkdir::WalkDir;

const COPY_CHUNK_SIZE: usize = 128 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Copy,
    Move,
    Delete { permanent: bool },
    CalcDirSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictDecision {
    Overwrite,
    OverwriteAll,
    Skip,
    SkipAll,
    Cancel,
}

#[derive(Debug, Clone)]
pub enum JobEvent {
    Started {
        kind: JobKind,
        total_files: usize,
        total_bytes: u64,
    },
    Progress {
        current_item: String,
        done_files: usize,
        total_files: usize,
        done_bytes: u64,
        total_bytes: u64,
    },
    Conflict {
        src: PathBuf,
        dst: PathBuf,
        src_size: u64,
        dst_size: u64,
    },
    DirSizeResult {
        path: PathBuf,
        bytes: u64,
        files: usize,
    },
    Finished {
        summary: String,
        errors: Vec<String>,
        cancelled: bool,
    },
}

pub fn make_dir(base_dir: &Path, name: &str) -> io::Result<PathBuf> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Directory name cannot be empty",
        ));
    }
    let target = {
        let p = Path::new(trimmed);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            base_dir.join(p)
        }
    };
    fs::create_dir_all(&target)?;
    Ok(target)
}

pub fn rename_item(src: &Path, new_name: &str) -> io::Result<PathBuf> {
    let trimmed = new_name.trim();
    if trimmed.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "New name cannot be empty",
        ));
    }
    let parent = src.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "Cannot rename root path")
    })?;
    let dst = parent.join(trimmed);
    if dst == src {
        return Ok(dst);
    }
    fs::rename(src, &dst)?;
    Ok(dst)
}

/// Resolves `(src, dst)` pairs from selected sources and a user-entered destination path.
pub fn resolve_transfer_pairs(
    sources: &[PathBuf],
    dest_input: &Path,
    source_base_dir: &Path,
) -> Vec<(PathBuf, PathBuf)> {
    let dest = if dest_input.is_absolute() {
        dest_input.to_path_buf()
    } else {
        source_base_dir.join(dest_input)
    };

    if sources.len() == 1 {
        let src = &sources[0];
        let ends_with_sep = dest_input
            .to_string_lossy()
            .ends_with(['\\', '/']);
        if dest.is_dir() || ends_with_sep {
            let name = src.file_name().unwrap_or_default();
            vec![(src.clone(), dest.join(name))]
        } else {
            vec![(src.clone(), dest)]
        }
    } else {
        sources
            .iter()
            .map(|src| {
                let name = src.file_name().unwrap_or_default();
                (src.clone(), dest.join(name))
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConflictPolicy {
    Ask,
    OverwriteAll,
    SkipAll,
}

fn scan_sources(sources: &[PathBuf]) -> (usize, u64) {
    let mut total_files = 0usize;
    let mut total_bytes = 0u64;

    for src in sources {
        if src.is_dir() {
            for entry in WalkDir::new(src).into_iter().flatten() {
                if entry.file_type().is_file() {
                    total_files += 1;
                    total_bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
                }
            }
        } else if src.is_file() {
            total_files += 1;
            total_bytes += fs::metadata(src).map(|m| m.len()).unwrap_or(0);
        }
    }
    (total_files.max(1), total_bytes)
}

pub fn execute_copy_or_move(
    is_move: bool,
    pairs: Vec<(PathBuf, PathBuf)>,
    event_tx: &mpsc::Sender<JobEvent>,
    conflict_rx: &mpsc::Receiver<ConflictDecision>,
    cancel_flag: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) {
    let kind = if is_move { JobKind::Move } else { JobKind::Copy };
    let sources: Vec<PathBuf> = pairs.iter().map(|(s, _)| s.clone()).collect();
    let (total_files, total_bytes) = scan_sources(&sources);

    let _ = event_tx.send(JobEvent::Started {
        kind,
        total_files,
        total_bytes,
    });
    notify_ui();

    let mut done_files = 0usize;
    let mut done_bytes = 0u64;
    let mut errors = Vec::new();
    let mut policy = ConflictPolicy::Ask;
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    for (src, dst) in &pairs {
        if cancel_flag.load(Ordering::Relaxed) {
            break;
        }

        if src == dst {
            continue;
        }

        // Guard against copying/moving a directory into itself
        if src.is_dir() && dst.starts_with(src) {
            errors.push(format!(
                "Cannot {} directory into itself: {}",
                if is_move { "move" } else { "copy" },
                src.display()
            ));
            continue;
        }

        // Fast-path rename for Move when destination does not yet exist
        if is_move && !dst.exists() {
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if fs::rename(src, dst).is_ok() {
                let (f_count, b_count) = scan_sources(std::slice::from_ref(src));
                done_files += f_count;
                done_bytes += b_count;
                let _ = event_tx.send(JobEvent::Progress {
                    current_item: src.display().to_string(),
                    done_files,
                    total_files,
                    done_bytes,
                    total_bytes,
                });
                notify_ui();
                continue;
            }
        }

        let mut item_had_error = false;
        let mut item_had_skip = false;

        if src.is_dir() {
            if let Err(e) = fs::create_dir_all(dst) {
                errors.push(format!("{}: {}", dst.display(), e));
                continue;
            }
            for entry in WalkDir::new(src).into_iter() {
                if cancel_flag.load(Ordering::Relaxed) {
                    break;
                }
                let entry = match entry {
                    Ok(e) => e,
                    Err(e) => {
                        errors.push(e.to_string());
                        item_had_error = true;
                        continue;
                    }
                };
                let rel = match entry.path().strip_prefix(src) {
                    Ok(r) => r,
                    Err(_) => continue,
                };
                if rel.as_os_str().is_empty() {
                    continue;
                }
                let target_path = dst.join(rel);
                if entry.file_type().is_dir() {
                    if let Err(e) = fs::create_dir_all(&target_path) {
                        errors.push(format!("{}: {}", target_path.display(), e));
                        item_had_error = true;
                    }
                } else {
                    match copy_single_file(
                        entry.path(),
                        &target_path,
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
                    ) {
                        Ok(CopyOutcome::Copied) => {
                            done_files += 1;
                            if is_move {
                                if let Err(e) = fs::remove_file(entry.path()) {
                                    errors.push(format!(
                                        "Removed copy source {}: {}",
                                        entry.path().display(),
                                        e
                                    ));
                                    item_had_error = true;
                                }
                            }
                        }
                        Ok(CopyOutcome::Skipped) => {
                            done_files += 1;
                            item_had_skip = true;
                        }
                        Ok(CopyOutcome::Cancelled) => break,
                        Err(e) => {
                            errors.push(format!("{}: {}", entry.path().display(), e));
                            item_had_error = true;
                        }
                    }
                }
            }

            if is_move
                && !cancel_flag.load(Ordering::Relaxed)
                && !item_had_error
                && !item_had_skip
            {
                if let Err(e) = fs::remove_dir_all(src) {
                    errors.push(format!("Cleanup {}: {}", src.display(), e));
                }
            }
        } else {
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match copy_single_file(
                src,
                dst,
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
            ) {
                Ok(CopyOutcome::Copied) => {
                    done_files += 1;
                    if is_move {
                        if let Err(e) = fs::remove_file(src) {
                            errors.push(format!("Remove {}: {}", src.display(), e));
                        }
                    }
                }
                Ok(CopyOutcome::Skipped) => {
                    done_files += 1;
                }
                Ok(CopyOutcome::Cancelled) => break,
                Err(e) => {
                    errors.push(format!("{}: {}", src.display(), e));
                }
            }
        }
    }

    let cancelled = cancel_flag.load(Ordering::Relaxed);
    let verb = if is_move { "Moved" } else { "Copied" };
    let summary = if cancelled {
        format!("Cancelled ({} {} of {} files)", verb, done_files, total_files)
    } else if errors.is_empty() {
        format!("{} {} item(s) successfully.", verb, pairs.len())
    } else {
        format!(
            "{} with {} error(s).",
            verb,
            errors.len()
        )
    };

    let _ = event_tx.send(JobEvent::Finished {
        summary,
        errors,
        cancelled,
    });
    notify_ui();
}

enum CopyOutcome {
    Copied,
    Skipped,
    Cancelled,
}

#[allow(clippy::too_many_arguments)]
fn copy_single_file(
    src: &Path,
    dst: &Path,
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
) -> io::Result<CopyOutcome> {
    if dst.exists() {
        match *policy {
            ConflictPolicy::SkipAll => return Ok(CopyOutcome::Skipped),
            ConflictPolicy::OverwriteAll => {}
            ConflictPolicy::Ask => {
                let src_size = fs::metadata(src).map(|m| m.len()).unwrap_or(0);
                let dst_size = fs::metadata(dst).map(|m| m.len()).unwrap_or(0);
                let _ = event_tx.send(JobEvent::Conflict {
                    src: src.to_path_buf(),
                    dst: dst.to_path_buf(),
                    src_size,
                    dst_size,
                });
                notify_ui();

                match conflict_rx.recv() {
                    Ok(ConflictDecision::Overwrite) => {}
                    Ok(ConflictDecision::OverwriteAll) => *policy = ConflictPolicy::OverwriteAll,
                    Ok(ConflictDecision::Skip) => return Ok(CopyOutcome::Skipped),
                    Ok(ConflictDecision::SkipAll) => {
                        *policy = ConflictPolicy::SkipAll;
                        return Ok(CopyOutcome::Skipped);
                    }
                    Ok(ConflictDecision::Cancel) | Err(_) => {
                        cancel_flag.store(true, Ordering::Relaxed);
                        return Ok(CopyOutcome::Cancelled);
                    }
                }
            }
        }
    }

    let mut reader = File::open(src)?;
    let mut writer = File::create(dst)?;
    let mut buf = vec![0u8; COPY_CHUNK_SIZE];

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            drop(writer);
            let _ = fs::remove_file(dst);
            return Ok(CopyOutcome::Cancelled);
        }
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
        *done_bytes += n as u64;

        if last_emit.elapsed() >= Duration::from_millis(50) {
            *last_emit = Instant::now();
            let _ = event_tx.send(JobEvent::Progress {
                current_item: src
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| src.display().to_string()),
                done_files,
                total_files,
                done_bytes: *done_bytes,
                total_bytes,
            });
            notify_ui();
        }
    }

    writer.flush()?;
    Ok(CopyOutcome::Copied)
}

pub fn execute_delete(
    targets: Vec<PathBuf>,
    permanent: bool,
    event_tx: &mpsc::Sender<JobEvent>,
    cancel_flag: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) {
    let total = targets.len();
    let _ = event_tx.send(JobEvent::Started {
        kind: JobKind::Delete { permanent },
        total_files: total,
        total_bytes: 0,
    });
    notify_ui();

    let mut done = 0usize;
    let mut errors = Vec::new();

    for target in &targets {
        if cancel_flag.load(Ordering::Relaxed) {
            break;
        }
        let _ = event_tx.send(JobEvent::Progress {
            current_item: target
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| target.display().to_string()),
            done_files: done,
            total_files: total,
            done_bytes: done as u64,
            total_bytes: total as u64,
        });
        notify_ui();

        let res = if permanent {
            if target.is_dir() {
                fs::remove_dir_all(target)
            } else {
                fs::remove_file(target)
            }
        } else {
            trash::delete(target).map_err(|e| io::Error::other(e.to_string()))
        };

        if let Err(e) = res {
            errors.push(format!("{}: {}", target.display(), e));
        }
        done += 1;
    }

    let cancelled = cancel_flag.load(Ordering::Relaxed);
    let summary = if cancelled {
        format!("Delete cancelled ({} of {} processed).", done, total)
    } else if errors.is_empty() {
        if permanent {
            format!("Permanently deleted {} item(s).", done)
        } else {
            format!("Moved {} item(s) to Recycle Bin.", done)
        }
    } else {
        format!("Delete completed with {} error(s).", errors.len())
    };

    let _ = event_tx.send(JobEvent::Finished {
        summary,
        errors,
        cancelled,
    });
    notify_ui();
}

pub fn execute_calc_dir_size(
    path: PathBuf,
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

    let mut total_bytes = 0u64;
    let mut total_files = 0usize;
    let mut last_emit = Instant::now();

    for entry in WalkDir::new(&path).into_iter().flatten() {
        if cancel_flag.load(Ordering::Relaxed) {
            break;
        }
        if entry.file_type().is_file() {
            total_files += 1;
            total_bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
            if last_emit.elapsed() >= Duration::from_millis(80) {
                last_emit = Instant::now();
                let _ = event_tx.send(JobEvent::Progress {
                    current_item: entry.path().display().to_string(),
                    done_files: total_files,
                    total_files: 0,
                    done_bytes: total_bytes,
                    total_bytes: 0,
                });
                notify_ui();
            }
        }
    }

    let cancelled = cancel_flag.load(Ordering::Relaxed);
    if !cancelled {
        let _ = event_tx.send(JobEvent::DirSizeResult {
            path: path.clone(),
            bytes: total_bytes,
            files: total_files,
        });
    }
    let _ = event_tx.send(JobEvent::Finished {
        summary: format!("Calculated size for {}", path.display()),
        errors: Vec::new(),
        cancelled,
    });
    notify_ui();
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn mkdir_and_rename_work() {
        let tmp = TempDir::new().unwrap();
        let created = make_dir(tmp.path(), "sub/nested").unwrap();
        assert!(created.is_dir());

        let renamed = rename_item(&created, "renamed_nested").unwrap();
        assert!(renamed.is_dir());
        assert!(!created.exists());
    }

    #[test]
    fn copy_recursive_and_conflict_skip_work() {
        let src_dir = TempDir::new().unwrap();
        let dst_dir = TempDir::new().unwrap();

        fs::create_dir_all(src_dir.path().join("folder/inner")).unwrap();
        fs::write(src_dir.path().join("folder/inner/a.txt"), "hello").unwrap();
        fs::write(src_dir.path().join("folder/b.txt"), "world").unwrap();

        // Pre-create b.txt in destination to test conflict Skip
        fs::create_dir_all(dst_dir.path().join("folder")).unwrap();
        fs::write(dst_dir.path().join("folder/b.txt"), "existing").unwrap();

        let (ev_tx, ev_rx) = mpsc::channel();
        let (cf_tx, cf_rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));

        let pairs = resolve_transfer_pairs(
            &[src_dir.path().join("folder")],
            dst_dir.path(),
            src_dir.path(),
        );

        let handle = std::thread::spawn(move || {
            execute_copy_or_move(false, pairs, &ev_tx, &cf_rx, &cancel, &|| {});
        });

        let mut saw_conflict = false;
        let mut finished_ok = false;
        while let Ok(ev) = ev_rx.recv() {
            match ev {
                JobEvent::Conflict { .. } => {
                    saw_conflict = true;
                    cf_tx.send(ConflictDecision::Skip).unwrap();
                }
                JobEvent::Finished { errors, cancelled, .. } => {
                    assert!(errors.is_empty());
                    assert!(!cancelled);
                    finished_ok = true;
                    break;
                }
                _ => {}
            }
        }
        handle.join().unwrap();

        assert!(saw_conflict);
        assert!(finished_ok);
        assert_eq!(
            fs::read_to_string(dst_dir.path().join("folder/inner/a.txt")).unwrap(),
            "hello"
        );
        // Existing b.txt was skipped and preserved
        assert_eq!(
            fs::read_to_string(dst_dir.path().join("folder/b.txt")).unwrap(),
            "existing"
        );
    }

    #[test]
    fn permanent_delete_removes_tree() {
        let tmp = TempDir::new().unwrap();
        let folder = tmp.path().join("to_delete");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("file.txt"), "bye").unwrap();

        let (ev_tx, ev_rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        execute_delete(vec![folder.clone()], true, &ev_tx, &cancel, &|| {});

        let mut done = false;
        while let Ok(ev) = ev_rx.try_recv() {
            if let JobEvent::Finished { errors, .. } = ev {
                assert!(errors.is_empty());
                done = true;
            }
        }
        assert!(done);
        assert!(!folder.exists());
    }
}
