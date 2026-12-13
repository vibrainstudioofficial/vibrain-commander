use crate::fs::ops::{ConflictDecision, JobEvent, JobKind};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Arc};

#[derive(Debug, Clone)]
pub struct PendingConflict {
    pub src: PathBuf,
    pub dst: PathBuf,
    pub src_size: u64,
    pub dst_size: u64,
}

pub struct ActiveJob {
    pub kind: JobKind,
    pub current_item: String,
    pub done_files: usize,
    pub total_files: usize,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub event_rx: mpsc::Receiver<JobEvent>,
    pub conflict_tx: Option<mpsc::Sender<ConflictDecision>>,
    pub cancel_flag: Arc<AtomicBool>,
    pub pending_conflict: Option<PendingConflict>,
}

impl ActiveJob {
    pub fn title(&self) -> &'static str {
        match self.kind {
            JobKind::Copy => "Copying...",
            JobKind::Move => "Moving...",
            JobKind::Delete { permanent: true } => "Deleting Permanently...",
            JobKind::Delete { permanent: false } => "Moving to Recycle Bin...",
            JobKind::CalcDirSize => "Calculating Directory Size...",
        }
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.total_bytes > 0 {
            (self.done_bytes as f32 / self.total_bytes as f32).clamp(0.0, 1.0)
        } else if self.total_files > 0 {
            (self.done_files as f32 / self.total_files as f32).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}
