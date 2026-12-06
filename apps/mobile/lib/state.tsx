/** Daemon state, persisted preferences, and the actions the screens call. */

import AsyncStorage from '@react-native-async-storage/async-storage';
import * as DocumentPicker from 'expo-document-picker';
import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { AppState } from 'react-native';

import type { Backend } from './api';
import { createBackend } from './backend';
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

const SAVED_KEY = 'quicdrop.saved.v1';
const FAST_POLL = 900;
const SLOW_POLL = 2600;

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

const QuicdropContext = createContext<QuicdropValue | null>(null);

function withPort(addr: string, port: number): string {
  const target = addr.trim();
  if (!port || !target) return target;
  if (target.startsWith('[')) {
    return target.includes(']:') ? target : `${target.replace(/\]$/, '')}]:${port}`;
  }
  const colons = (target.match(/:/g) || []).length;
  if (colons === 0) return `${target}:${port}`;
  if (colons === 1) return /:\d+$/.test(target) ? target : `${target}:${port}`;
  return `[${target}]:${port}`;
}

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

  const applySaved = useCallback((saved: SavedAddress[]) => {
    savedRef.current = saved;
    setState((previous) => ({ ...previous, saved }));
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
  }, []);

  const refresh = useCallback(() => {
    const backend = backendRef.current;
    if (!backend) return;
    load(backend).catch((cause: unknown) => {
      setError(cause instanceof Error ? cause.message : String(cause));
    });
  }, [load]);

  useEffect(() => {
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | null = null;
    let running = false;

    const tick = async () => {
      if (!alive) return;
      const backend = backendRef.current;
      if (backend && !running && AppState.currentState === 'active') {
        running = true;
        try {
          await load(backend);
        } catch (cause) {
          setError(cause instanceof Error ? cause.message : String(cause));
        } finally {
          running = false;
        }
      }
      const delay = activeRef.current > 0 ? FAST_POLL : SLOW_POLL;
      if (alive) timer = setTimeout(tick, delay);
    };

    (async () => {
      try {
        const savedRaw = await AsyncStorage.getItem(SAVED_KEY);
        if (savedRaw && alive) {
          applySaved(JSON.parse(savedRaw) as SavedAddress[]);
        }
      } catch {
        // A corrupt preferences blob falls back to an empty list.
      }
      try {
        const backend = await createBackend();
        if (!alive) return;
        backendRef.current = backend;
        setDemo(backend.kind === 'demo');
        await load(backend);
      } catch (cause) {
        if (alive) setError(cause instanceof Error ? cause.message : String(cause));
      }
      if (alive) timer = setTimeout(tick, SLOW_POLL);
    })();

    return () => {
      alive = false;
      if (timer) clearTimeout(timer);
    };
  }, [applySaved, load]);

  const persistSaved = useCallback(
    async (saved: SavedAddress[]) => {
      applySaved(saved);
      try {
        await AsyncStorage.setItem(SAVED_KEY, JSON.stringify(saved));
      } catch {
        // Persistence is best-effort; the list still works for this session.
      }
    },
    [applySaved],
  );

  const devices = useMemo<DeviceRow[]>(() => {
    const rows = new Map<string, DeviceRow>();
    const captured = new Map<string, { deviceId: string; platform: string; name: string }>();
    for (const transfer of state.transfers) {
      const addr = transfer.peer_addr || transfer.peer_id;
      if (transfer.captured_peer && addr) {
        captured.set(addr, {
          deviceId: transfer.captured_peer.device_id,
          platform: transfer.captured_peer.platform,
          name: transfer.captured_peer.name,
        });
      }
    }

    for (const peer of state.peers) {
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

    for (const entry of state.saved) {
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
        state: state.peers.some((peer) => peer.addr === entry.addr) ? 'live' : 'unknown',
        captured: match,
      });
    }

    return [...rows.values()].sort((a, b) => Number(a.saved) - Number(b.saved) || a.name.localeCompare(b.name));
  }, [state.peers, state.saved, state.transfers]);

  const run = useCallback(
    async <T,>(work: (backend: Backend) => Promise<T>): Promise<T> => {
      const backend = backendRef.current;
      if (!backend) throw new Error('daemon is not running yet');
      setBusy(true);
      try {
        const result = await work(backend);
        await load(backend);
        return result;
      } finally {
        setBusy(false);
      }
    },
    [load],
  );

  const guard = useCallback(async (work: () => Promise<void>) => {
    try {
      await work();
      setError(null);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    }
  }, []);

  const sendFromPaths = useCallback(
    async (device: DeviceRow, paths: string[]) => {
      if (!paths.length) return;
      await guard(async () => {
        await run((backend) =>
          backend.send({
            to: device.saved && !device.deviceId ? device.addr : device.deviceId || device.addr,
            device_id: device.deviceId || undefined,
            peer_name: device.name,
            paths,
            concurrency: 8,
          }),
        );
        setView('transfers');
      });
    },
    [guard, run],
  );

  const sendFiles = useCallback(
    async (device: DeviceRow) => {
      await guard(async () => {
        const picked = await DocumentPicker.getDocumentAsync({
          multiple: true,
          copyToCacheDirectory: true,
        });
        if (picked.canceled) return;
        const paths = picked.assets
          .map((asset) => decodeURIComponent(asset.uri.replace('file://', '')))
          .filter(Boolean);
        await sendFromPaths(device, paths);
      });
    },
    [guard, sendFromPaths],
  );

  const cancel = useCallback(
    async (id: string) => guard(async () => run((backend) => backend.cancel(id))),
    [guard, run],
  );

  const respond = useCallback(
    async (id: string, accept: boolean, remember: boolean) =>
      guard(async () =>
        run(async (backend) => {
          await backend.respond(id, accept, remember);
          if (remember) {
            const trust = await backend.trust();
            setState((previous) => ({ ...previous, trust }));
          }
        }),
      ),
    [guard, run],
  );

  const forget = useCallback(
    async (deviceId: string) => guard(async () => run((backend) => backend.forget(deviceId))),
    [guard, run],
  );

  const addAddress = useCallback(
    async (addr: string, label: string, port: string): Promise<string | null> => {
      const numeric = Number(port);
      const withPortValue = withPort(
        addr,
        Number.isFinite(numeric) && numeric > 0 && numeric <= 65535
          ? numeric
          : state.status?.quic_port ?? 53320,
      );
      if (!withPortValue) return null;
      if (savedRef.current.some((entry) => entry.addr === withPortValue)) {
        setError(`${withPortValue} is already in the list.`);
        return null;
      }
      const next: SavedAddress[] = [
        ...savedRef.current,
        { addr: withPortValue, label: label.trim(), device_id: '', platform: '' },
      ];
      await persistSaved(next);
      return withPortValue;
    },
    [persistSaved, state.status?.quic_port],
  );

  const removeAddress = useCallback(
    async (addr: string) => {
      await persistSaved(savedRef.current.filter((entry) => entry.addr !== addr));
    },
    [persistSaved],
  );

  const linkAddress = useCallback(
    async (addr: string, deviceId: string, platform: string, label: string) => {
      const next = savedRef.current.map((entry) =>
        entry.addr === addr
          ? { ...entry, device_id: deviceId, platform: platform || entry.platform, label }
          : entry,
      );
      await persistSaved(next);
    },
    [persistSaved],
  );

  const patchConfig = useCallback(
    async (patch: { name?: string; policy?: Policy; concurrency?: number; outDir?: string }) => {
      await guard(async () => {
        await run(async (backend) => {
          await backend.patchConfig({
            name: patch.name,
            policy: patch.policy,
            concurrency: patch.concurrency,
            out_dir: patch.outDir,
          });
        });
      });
    },
    [guard, run],
  );

  const clearHistory = useCallback(
    async () => guard(async () => run((backend) => backend.clearHistory())),
    [guard, run],
  );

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
    sendFiles,
    sendFromPaths,
    cancel,
    respond,
    forget,
    addAddress,
    removeAddress,
    linkAddress,
    patchConfig,
    clearHistory,
    clearError: () => setError(null),
  };

  return <QuicdropContext.Provider value={value}>{children}</QuicdropContext.Provider>;
}

export function useQuicdrop(): QuicdropValue {
  const value = useContext(QuicdropContext);
  if (!value) throw new Error('useQuicdrop must be used inside QuicdropProvider');
  return value;
}
