/** Daemon state, persisted preferences, and the actions the screens call. */

import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';

import type { Backend } from './api';
import { publishReceived } from './downloads';
import { useActions } from './state/actions';
import { buildDeviceRows, type DeviceRow } from './state/devices';
import { usePolling } from './state/polling';
import type {
  ApprovalView,
  ConfigView,
  PeerView,
  Policy,
  SavedAddress,
  Status,
  TransferView,
  TrustedPeer,
} from './types';

interface DaemonState {
  status: Status | null;
  peers: PeerView[];
  transfers: TransferView[];
  trust: TrustedPeer[];
  config: ConfigView | null;
  approvals: ApprovalView[];
  saved: SavedAddress[];
}

export interface QuicdropValue extends DaemonState {
  view: 'devices' | 'transfers';
  setView: (view: 'devices' | 'transfers') => void;
  devices: DeviceRow[];
  busy: boolean;
  error: string | null;
  demo: boolean;
  activeCount: number;
  refresh: () => void;
  sendFiles: (device: DeviceRow) => Promise<void>;
  sendFromPaths: (device: DeviceRow, paths: string[]) => Promise<void>;
  cancel: (id: string) => Promise<void>;
  respond: (id: string, accept: boolean, remember: boolean) => Promise<void>;
  forget: (deviceId: string) => Promise<void>;
  addAddress: (addr: string, label: string, port: string) => Promise<string | null>;
  removeAddress: (addr: string) => Promise<void>;
  linkAddress: (addr: string, deviceId: string, platform: string, label: string) => Promise<void>;
  patchConfig: (patch: {
    name?: string;
    policy?: Policy;
    concurrency?: number;
    outDir?: string;
  }) => Promise<void>;
  clearHistory: () => Promise<void>;
  clearError: () => void;
}

export type { DeviceRow, RouteState } from './state/devices';

const QuicdropContext = createContext<QuicdropValue | null>(null);

export function QuicdropProvider({ children }: { children: ReactNode }) {
  const backendRef = useRef<Backend | null>(null);
  const [state, setState] = useState<DaemonState>({
    status: null,
    peers: [],
    transfers: [],
    trust: [],
    config: null,
    approvals: [],
    saved: [],
  });
  const [view, setView] = useState<'devices' | 'transfers'>('devices');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [demo, setDemo] = useState(false);
  const savedRef = useRef<SavedAddress[]>([]);
  const activeRef = useRef(0);
  const seenTransfers = useRef<Map<string, string>>(new Map());
  const delivering = useRef<Set<string>>(new Set());

  const applySaved = useCallback((saved: SavedAddress[]) => {
    savedRef.current = saved;
    setState((previous) => ({ ...previous, saved }));
  }, []);

  /** A received file is only useful once the phone can find it outside the app. */
  const deliver = useCallback(async (backend: Backend, transfer: TransferView) => {
    for (const file of transfer.files) {
      try {
        await publishReceived(backend.outDir, file.name);
      } catch (cause) {
        // A file that cannot be moved stays in the app folder; the banner says why.
        setError(
          `${file.name} stayed in the app folder: ${cause instanceof Error ? cause.message : String(cause)}`,
        );
      }
    }
  }, []);

  const load = useCallback(async (backend: Backend) => {
    const [status, peers, transfers, trust, config, approvals] = await Promise.all([
      backend.status(),
      backend.peers(),
      backend.transfers(),
      backend.trust(),
      backend.config(),
      backend.approvals(),
    ]);
    activeRef.current = transfers.filter((item) => item.status === 'active').length;

    // Publish only what this session saw finish, so a transfer from an older run is not
    // published twice.
    const seen = seenTransfers.current;
    for (const transfer of transfers) {
      const previous = seen.get(transfer.id);
      seen.set(transfer.id, transfer.status);
      if (previous !== 'active' || transfer.status !== 'done' || transfer.direction !== 'in') {
        continue;
      }
      if (delivering.current.has(transfer.id)) continue;
      delivering.current.add(transfer.id);
      void deliver(backend, transfer);
    }
    setState((previous) => ({
      ...previous,
      status,
      peers,
      transfers,
      trust,
      config,
      approvals,
    }));
    setError(null);
  }, [deliver]);

  const refresh = useCallback(() => {
    const backend = backendRef.current;
    if (!backend) return;
    load(backend).catch((cause: unknown) => {
      setError(cause instanceof Error ? cause.message : String(cause));
    });
  }, [load]);

  usePolling({
    backendRef,
    activeRef,
    load,
    onSaved: applySaved,
    onDemo: setDemo,
    onError: setError,
  });

  const devices = useMemo<DeviceRow[]>(
    () => buildDeviceRows(state.peers, state.saved, state.transfers),
    [state.peers, state.saved, state.transfers],
  );

  const setTrust = useCallback((trust: TrustedPeer[]) => {
    setState((previous) => ({ ...previous, trust }));
  }, []);

  const actions = useActions({
    backendRef,
    load,
    applySaved,
    savedRef,
    setBusy,
    setError,
    setView,
    setTrust,
    quicPort: state.status?.quic_port,
  });

  const value: QuicdropValue = {
    ...state,
    view,
    setView,
    devices,
    busy,
    error,
    demo,
    activeCount: state.transfers.filter((transfer) => transfer.status === 'active').length,
    refresh,
    ...actions,
    clearError: () => setError(null),
  };

  return <QuicdropContext.Provider value={value}>{children}</QuicdropContext.Provider>;
}

export function useQuicdrop(): QuicdropValue {
  const value = useContext(QuicdropContext);
  if (!value) throw new Error('useQuicdrop must be used inside QuicdropProvider');
  return value;
}
