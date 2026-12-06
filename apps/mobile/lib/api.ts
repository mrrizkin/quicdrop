/** Typed client for the daemon's loopback JSON API. */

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

export interface Backend {
  readonly kind: 'native' | 'demo';
  readonly outDir: string;
  status(): Promise<Status>;
  peers(): Promise<PeerView[]>;
  transfers(): Promise<TransferView[]>;
  trust(): Promise<TrustedPeer[]>;
  config(): Promise<ConfigView>;
  approvals(): Promise<ApprovalView[]>;
  send(request: SendRequest): Promise<void>;
  cancel(id: string): Promise<void>;
  clearHistory(): Promise<void>;
  respond(id: string, accept: boolean, remember: boolean): Promise<void>;
  forget(deviceId: string): Promise<void>;
  probe(addr: string, deviceId?: string): Promise<{ ok: boolean; error?: string }>;
  patchConfig(patch: {
    out_dir?: string;
    policy?: Policy;
    concurrency?: number;
    name?: string;
  }): Promise<void>;
  shutdown(): Promise<void>;
}

export class HttpBackend implements Backend {
  readonly kind = 'native' as const;

  constructor(
    private readonly base: string,
    private readonly token: string,
    readonly outDir: string,
  ) {}

  private async request<T>(method: string, path: string, body?: unknown): Promise<T> {
    const response = await fetch(`${this.base}${path}`, {
      method,
      headers: {
        authorization: `Bearer ${this.token}`,
        ...(body === undefined ? {} : { 'content-type': 'application/json' }),
      },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    const text = await response.text();
    const parsed = text ? JSON.parse(text) : null;
    if (!response.ok) {
      const message =
        parsed && typeof parsed === 'object' && 'error' in parsed
          ? String((parsed as { error: unknown }).error)
          : `request failed (${response.status})`;
      throw new Error(message);
    }
    return parsed as T;
  }

  status() {
    return this.request<Status>('GET', '/api/status');
  }

  peers() {
    return this.request<PeerView[]>('GET', '/api/peers');
  }

  transfers() {
    return this.request<TransferView[]>('GET', '/api/transfers?limit=50');
  }

  trust() {
    return this.request<TrustedPeer[]>('GET', '/api/trust');
  }

  config() {
    return this.request<ConfigView>('GET', '/api/config');
  }

  approvals() {
    return this.request<ApprovalView[]>('GET', '/api/approvals');
  }

  async send(request: SendRequest) {
    await this.request('POST', '/api/send', request);
  }

  async cancel(id: string) {
    await this.request('POST', `/api/transfers/${encodeURIComponent(id)}/cancel`);
  }

  async clearHistory() {
    await this.request('POST', '/api/transfers/clear');
  }

  async respond(id: string, accept: boolean, remember: boolean) {
    await this.request('POST', `/api/approvals/${encodeURIComponent(id)}`, {
      accept,
      remember,
    });
  }

  async forget(deviceId: string) {
    await this.request('DELETE', `/api/trust/${encodeURIComponent(deviceId.slice(0, 16))}`);
  }

  probe(addr: string, deviceId?: string) {
    return this.request<{ ok: boolean; error?: string }>('POST', '/api/probe', {
      addr,
      device_id: deviceId || undefined,
    });
  }

  async patchConfig(patch: {
    out_dir?: string;
    policy?: Policy;
    concurrency?: number;
    name?: string;
  }) {
    await this.request('PATCH', '/api/config', patch);
  }

  async shutdown() {
    // The native module owns the daemon's lifetime; the UI never stops it on its own.
  }
}
