/** Presentation helpers shared by the transfer list and approval sheet. */

import type { FileView, TransferStatus, TransferView } from './types';

export function fmtBytes(bytes: number): string {
  const value = Number(bytes) || 0;
  if (value < 1024) return `${value} B`;
  const units = ['KiB', 'MiB', 'GiB', 'TiB'];
  let size = value;
  let index = -1;
  do {
    size /= 1024;
    index += 1;
  } while (size >= 1024 && index < units.length - 1);
  return `${size >= 100 ? size.toFixed(0) : size.toFixed(1)} ${units[index]}`;
}

export function fmtRate(bytesPerSecond: number): string | null {
  if (!Number.isFinite(bytesPerSecond) || bytesPerSecond <= 0) return null;
  return `${fmtBytes(bytesPerSecond)}/s`;
}

export function fmtEta(seconds: number): string | null {
  if (!Number.isFinite(seconds) || seconds <= 0) return null;
  if (seconds < 60) return `${Math.ceil(seconds)}s left`;
  if (seconds < 3600) return `${Math.ceil(seconds / 60)}m left`;
  return `${Math.ceil(seconds / 3600)}h left`;
}

export function timeAgo(unixSeconds: number): string {
  if (!unixSeconds) return 'just now';
  const secs = Math.max(0, Math.floor(Date.now() / 1000) - unixSeconds);
  if (secs < 60) return 'just now';
  if (secs < 3600) return `${Math.floor(secs / 60)}m ago`;
  if (secs < 86400) return `${Math.floor(secs / 3600)}h ago`;
  return `${Math.floor(secs / 86400)}d ago`;
}

export function shortId(id: string): string {
  return (id || '').slice(0, 8);
}

export function initial(name: string): string {
  const clean = (name || '?').trim();
  return (clean ? clean[0] : '?').toUpperCase();
}

export type Phase = 'active' | 'verifying' | 'waiting' | 'done' | 'failed' | 'declined' | 'cancelled';

export function transferPhase(transfer: TransferView): Phase {
  if (transfer.status === 'active') {
    if (transfer.total_bytes > 0 && transfer.transferred >= transfer.total_bytes) {
      return transfer.direction === 'in' ? 'verifying' : 'waiting';
    }
    return 'active';
  }
  return transfer.status;
}

export function phaseLabel(phase: Phase): string {
  switch (phase) {
    case 'active':
      return 'Transferring';
    case 'verifying':
      return 'Verifying';
    case 'waiting':
      return 'Finishing';
    case 'done':
      return 'Done';
    case 'failed':
      return 'Failed';
    case 'declined':
      return 'Declined';
    case 'cancelled':
      return 'Cancelled';
  }
}

export function isRunning(status: TransferStatus): boolean {
  return status === 'active';
}

export type FilePhase = 'active' | 'queue' | 'done' | 'failed';

export function filePhase(file: FileView): FilePhase {
  if (file.ok === true) return 'done';
  if (file.ok === false) return 'failed';
  return (file.done ?? 0) > 0 ? 'active' : 'queue';
}

/** Shared folder shares keep their root directory as the first path segment. */
export function folderRoot(transfer: TransferView): string | null {
  if (!transfer.files.length) return null;
  const roots = new Set<string>();
  for (const file of transfer.files) {
    const slash = file.name.indexOf('/');
    if (slash <= 0) return null;
    roots.add(file.name.slice(0, slash));
  }
  return roots.size === 1 ? [...roots][0] : `${roots.size} folders`;
}

export function transferTitle(transfer: TransferView): string {
  const root = folderRoot(transfer);
  if (root) return root;
  if (transfer.files.length === 1) return transfer.files[0].name;
  return `${transfer.files.length} files`;
}

export function progressRatio(transfer: TransferView): number {
  if (transfer.total_bytes <= 0) return 0;
  return Math.min(1, Math.max(0, transfer.transferred / transfer.total_bytes));
}

/** Deterministic byte formatter for the file picker summary. */
export function summarize(paths: string[]): string {
  if (paths.length === 1) return paths[0].split('/').pop() ?? paths[0];
  return `${paths.length} files`;
}
