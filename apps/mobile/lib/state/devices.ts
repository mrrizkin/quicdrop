/** Device rows built from nearby peers, saved addresses, and captured identities. */

import type { PeerView, SavedAddress, TransferView } from '../types';

export type RouteState = 'live' | 'lost' | 'unknown';

export interface DeviceRow {
  key: string;
  deviceId: string;
  name: string;
  label: string;
  platform: string;
  addr: string;
  trusted: boolean;
  saved: boolean;
  state: RouteState;
  captured?: { deviceId: string; platform: string; name: string };
}

export function buildDeviceRows(
  peers: PeerView[],
  saved: SavedAddress[],
  transfers: TransferView[],
): DeviceRow[] {
  const rows = new Map<string, DeviceRow>();
  const captured = new Map<string, { deviceId: string; platform: string; name: string }>();
  for (const transfer of transfers) {
    const addr = transfer.peer_addr || transfer.peer_id;
    if (transfer.captured_peer && addr) {
      captured.set(addr, {
        deviceId: transfer.captured_peer.device_id,
        platform: transfer.captured_peer.platform,
        name: transfer.captured_peer.name,
      });
    }
  }

  for (const peer of peers) {
    if (!peer.addr) continue;
    const key = peer.device_id ? `nearby:${peer.device_id}` : `nearby:${peer.addr}`;
    rows.set(key, {
      key,
      deviceId: peer.device_id,
      name: peer.name || peer.addr,
      label: '',
      platform: peer.platform,
      addr: peer.addr,
      trusted: peer.trusted,
      saved: false,
      state: 'live',
      captured: captured.get(peer.addr),
    });
  }

  for (const entry of saved) {
    const key = `saved:${entry.addr}`;
    const match = captured.get(entry.addr);
    rows.set(key, {
      key,
      deviceId: entry.device_id,
      name: entry.label || entry.device_id || entry.addr,
      label: entry.label,
      platform: entry.platform,
      addr: entry.addr,
      trusted: false,
      saved: true,
      state: peers.some((peer) => peer.addr === entry.addr) ? 'live' : 'unknown',
      captured: match,
    });
  }

  return [...rows.values()].sort((a, b) => Number(a.saved) - Number(b.saved) || a.name.localeCompare(b.name));
}
