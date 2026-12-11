/** In-memory stand-in used when the native daemon module is not part of the build. */

import type { Backend } from './api';
import type {
  ApprovalView,
  ConfigView,
  PeerView,
  Policy,
  SendRequest,
  Status,
  TransferView,
  TrustedPeer,
} from './types';

const PEER: PeerView = {
  device_id: '9f3c1a77b0d2442e9f3c1a77b0d2442e',
  name: 'Pixel 9',
  platform: 'android',
  addr: '192.168.1.42:53320',
  source: 'mdns',
  trusted: false,
  last_seen: Math.floor(Date.now() / 1000),
};

let counter = 0;

export class DemoBackend implements Backend {
  readonly kind = 'demo' as const;
  private items: TransferView[] = [];
  private pending: ApprovalView[] = [];
  private trusted: TrustedPeer[] = [];
  private policy: Policy = 'ask';
  private name = 'This device';

  constructor(readonly outDir: string) {}

  async status(): Promise<Status> {
    return {
      name: this.name,
      device_id: 'demo0000aaaa1111bbbb2222cccc3333',
      short_id: 'demo0000',
      platform: 'demo',
      version: '2026.44.15',
      api: '127.0.0.1:0',
      quic_port: 53320,
      discovery_port: 53321,
      local_addrs: ['192.168.1.7'],
      config_dir: '/demo',
      out_dir: this.outDir,
      policy: this.policy,
    };
  }

  async peers(): Promise<PeerView[]> {
    return [PEER];
  }

  async transfers(): Promise<TransferView[]> {
    return this.items;
  }

  async trust(): Promise<TrustedPeer[]> {
    return this.trusted;
  }

  async config(): Promise<ConfigView> {
    return { out_dir: this.outDir, policy: this.policy, concurrency: 8 };
  }

  async approvals(): Promise<ApprovalView[]> {
    return this.pending;
  }

  async send(request: SendRequest): Promise<void> {
    counter += 1;
    const total = 4_200_000 + counter * 90_000;
    const transfer: TransferView = {
      id: `demo-${counter}`,
      direction: 'out',
      peer_id: request.device_id || PEER.device_id,
      peer_name: request.peer_name || PEER.name,
      peer_addr: request.to,
      files: [
        { name: 'IMG_4821.HEIC', size: Math.round(total * 0.62), done: 0, ok: null },
        { name: 'IMG_4822.HEIC', size: Math.round(total * 0.38), done: 0, ok: null },
      ],
      total_bytes: total,
      transferred: 0,
      status: 'active',
      started_at: Math.floor(Date.now() / 1000),
      error: null,
    };
    this.items = [transfer, ...this.items];
    this.advance(transfer);
  }

  private advance(transfer: TransferView) {
    const step = Math.max(1, Math.round(transfer.total_bytes / 26));
    const timer = setInterval(() => {
      const fresh = this.items.find((item) => item.id === transfer.id);
      if (!fresh || fresh.status !== 'active') {
        clearInterval(timer);
        return;
      }
      fresh.transferred = Math.min(fresh.total_bytes, fresh.transferred + step);
      const ratio = fresh.transferred / fresh.total_bytes;
      fresh.files = fresh.files.map((file) => ({
        ...file,
        done: Math.round(file.size * ratio),
        ok: ratio >= 1 ? true : null,
      }));
      if (fresh.transferred >= fresh.total_bytes) {
        fresh.status = 'done';
        fresh.finished_at = Math.floor(Date.now() / 1000);
        fresh.duration_ms = 4200;
        fresh.avg_bps = Math.round(fresh.total_bytes / 4.2);
        clearInterval(timer);
      }
    }, 160);
  }

  async cancel(id: string): Promise<void> {
    this.items = this.items.map((transfer) =>
      transfer.id === id ? { ...transfer, status: 'cancelled' } : transfer,
    );
  }

  async clearHistory(): Promise<void> {
    this.items = this.items.filter((transfer) => transfer.status === 'active');
  }

  async respond(id: string, accept: boolean): Promise<void> {
    this.pending = this.pending.filter((approval) => approval.id !== id);
    if (accept) {
      counter += 1;
      this.items = [
        {
          id: `demo-in-${counter}`,
          direction: 'in',
          peer_id: PEER.device_id,
          peer_name: PEER.name,
          peer_addr: PEER.addr,
          files: [{ name: 'screenshot.png', size: 480_000, done: 480_000, ok: true }],
          total_bytes: 480_000,
          transferred: 480_000,
          status: 'done',
          started_at: Math.floor(Date.now() / 1000),
          finished_at: Math.floor(Date.now() / 1000),
          duration_ms: 900,
          avg_bps: 533_000,
          error: null,
        },
        ...this.items,
      ];
    }
  }

  async forget(deviceId: string): Promise<void> {
    this.trusted = this.trusted.filter((peer) => peer.device_id !== deviceId);
  }

  async probe(): Promise<{ ok: boolean }> {
    return { ok: true };
  }

  async patchConfig(patch: { policy?: Policy; name?: string }): Promise<void> {
    if (patch.policy) this.policy = patch.policy;
    if (patch.name) this.name = patch.name;
  }

  async shutdown(): Promise<void> {}
}
