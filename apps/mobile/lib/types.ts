/** Wire shapes published by the QuicDrop daemon's loopback API. */

export type Direction = 'in' | 'out';
export type TransferStatus = 'active' | 'done' | 'failed' | 'declined' | 'cancelled';
export type Policy = 'ask' | 'auto' | 'deny';

export interface FileView {
  name: string;
  size: number;
  done?: number;
  ok?: boolean | null;
}

export interface CapturedPeer {
  device_id: string;
  name: string;
  platform: string;
}

export interface TransferView {
  id: string;
  direction: Direction;
  peer_id: string;
  peer_name: string;
  peer_addr?: string | null;
  files: FileView[];
  total_bytes: number;
  transferred: number;
  status: TransferStatus;
  error?: string | null;
  started_at: number;
  finished_at?: number | null;
  duration_ms?: number | null;
  avg_bps?: number | null;
  captured_peer?: CapturedPeer | null;
}

export interface PeerView {
  device_id: string;
  name: string;
  platform: string;
  addr: string;
  source: string;
  trusted: boolean;
  last_seen: number;
}

export interface TrustedPeer {
  device_id: string;
  name: string;
  platform?: string;
  first_seen?: number;
  last_seen?: number;
}

export interface ApprovalView {
  id: string;
  peer_id: string;
  peer_name: string;
  peer_platform: string;
  files: FileView[];
  total_bytes: number;
  requested_at: number;
  timeout_secs: number;
}

export interface Status {
  name: string;
  device_id: string;
  short_id: string;
  platform: string;
  version: string;
  api: string;
  quic_port: number;
  discovery_port: number;
  local_addrs: string[];
  config_dir: string;
  out_dir: string;
  policy: Policy;
}

export interface ConfigView {
  out_dir: string;
  policy: Policy;
  concurrency: number;
}

export interface SavedAddress {
  addr: string;
  label: string;
  device_id: string;
  platform: string;
  decline_link?: boolean;
}

export interface SendRequest {
  to: string;
  device_id?: string;
  peer_name?: string;
  paths: string[];
  concurrency?: number;
}
