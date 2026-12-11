use qd_daemon::{Direction, FileView, TransferStatus, TransferView};

// ---------------------------------------------------------------- transfers

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Active,
    Verifying,
    Waiting,
    Done,
    Failed,
    Declined,
    Cancelled,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Transferring",
            Self::Verifying => "Verifying",
            Self::Waiting => "Finishing",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Declined => "Declined",
            Self::Cancelled => "Cancelled",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Done | Self::Failed | Self::Declined | Self::Cancelled
        )
    }

    pub fn is_running(self) -> bool {
        matches!(self, Self::Active | Self::Verifying | Self::Waiting)
    }

    /// Lower sorts first: work in flight, then finished transfers.
    pub fn rank(self) -> u8 {
        match self {
            Self::Active => 0,
            Self::Verifying | Self::Waiting => 1,
            _ => 2,
        }
    }
}

pub fn transfer_phase(transfer: &TransferView) -> Phase {
    match transfer.status {
        TransferStatus::Active => {
            if transfer.total_bytes > 0 && transfer.transferred >= transfer.total_bytes {
                match transfer.direction {
                    Direction::In => Phase::Verifying,
                    Direction::Out => Phase::Waiting,
                }
            } else {
                Phase::Active
            }
        }
        TransferStatus::Done => Phase::Done,
        TransferStatus::Failed => Phase::Failed,
        TransferStatus::Declined => Phase::Declined,
        TransferStatus::Cancelled => Phase::Cancelled,
    }
}

pub fn compare_transfers(a: &TransferView, b: &TransferView) -> std::cmp::Ordering {
    transfer_phase(a)
        .rank()
        .cmp(&transfer_phase(b).rank())
        .then_with(|| b.started_at.cmp(&a.started_at))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePhase {
    Active,
    Queue,
    Done,
    Failed,
}

impl FilePhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "In progress",
            Self::Queue => "Queued",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }
}

pub fn file_phase(file: &FileView) -> FilePhase {
    match file.ok {
        Some(true) => FilePhase::Done,
        Some(false) => FilePhase::Failed,
        None if file.done > 0 => FilePhase::Active,
        None => FilePhase::Queue,
    }
}

fn file_rank(file: &FileView) -> u8 {
    match file.ok {
        Some(_) => 2,
        None if file.size > 0 && file.done >= file.size => 1,
        None => 0,
    }
}

/// Files that are still moving come first; byte-complete files awaiting verdict come last.
pub fn sorted_file_indices(files: &[FileView]) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..files.len()).collect();
    indices.sort_by_key(|&index| (file_rank(&files[index]), index));
    indices
}

/// A shared folder keeps its top-level directory as the first path segment of every file.
pub fn folder_root(transfer: &TransferView) -> Option<String> {
    if transfer.files.is_empty() {
        return None;
    }
    let mut roots: Vec<&str> = Vec::new();
    for file in &transfer.files {
        let (root, _) = file.name.split_once('/')?;
        if root.is_empty() {
            return None;
        }
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    Some(if roots.len() == 1 {
        roots[0].to_string()
    } else {
        format!("{} folders", roots.len())
    })
}

/// Keep the furthest progress and the terminal status from a late snapshot.
pub fn merge_transfer_view(
    current: Option<&TransferView>,
    incoming: &TransferView,
) -> TransferView {
    let Some(current) = current else {
        return incoming.clone();
    };
    let files = incoming
        .files
        .iter()
        .enumerate()
        .map(|(index, file)| {
            let Some(old) = current.files.get(index) else {
                return file.clone();
            };
            FileView {
                name: file.name.clone(),
                size: file.size,
                done: old.done.max(file.done),
                ok: file.ok.or(old.ok),
            }
        })
        .collect();
    let settled = transfer_phase(current).is_terminal();
    let total_bytes = if current.transferred > 0 && current.total_bytes > 0 {
        current.total_bytes
    } else if incoming.total_bytes > 0 {
        incoming.total_bytes
    } else {
        current.total_bytes
    };
    TransferView {
        status: if settled {
            current.status
        } else {
            incoming.status
        },
        transferred: current.transferred.max(incoming.transferred),
        total_bytes,
        files,
        error: incoming.error.clone().or_else(|| current.error.clone()),
        finished_at: incoming.finished_at.or(current.finished_at),
        duration_ms: if settled {
            current.duration_ms
        } else {
            incoming.duration_ms.or(current.duration_ms)
        },
        avg_bps: if settled {
            current.avg_bps
        } else {
            incoming.avg_bps.or(current.avg_bps)
        },
        ..incoming.clone()
    }
}

pub fn merge_transfers(current: &[TransferView], incoming: Vec<TransferView>) -> Vec<TransferView> {
    let mut merged: Vec<TransferView> = incoming
        .iter()
        .map(|transfer| {
            let old = current.iter().find(|t| t.id == transfer.id);
            merge_transfer_view(old, transfer)
        })
        .collect();
    merged.sort_by(compare_transfers);
    merged.truncate(50);
    merged
}
