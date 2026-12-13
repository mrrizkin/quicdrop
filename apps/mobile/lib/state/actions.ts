/** The commands the screens call; each one runs against the daemon backend. */

import * as DocumentPicker from 'expo-document-picker';
import { Directory, File, Paths } from 'expo-file-system';
import { useCallback } from 'react';

import type { Backend } from '../api';
import type { Policy, SavedAddress, TrustedPeer } from '../types';
import type { DeviceRow } from './devices';
import { persistPolicy, persistSaved as writeSaved } from './persistence';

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

/**
 * A picked file lands in the cache under a random name, and the picker may hand it over before
 * its copy finishes. Copy it to an outbox under the name the user picked, and wait until the
 * copy has the size the picker reported, so the peer never receives a truncated file.
 */
async function stageForSend(assets: DocumentPicker.DocumentPickerAsset[]): Promise<string[]> {
  const outbox = new Directory(Paths.cache, 'outbox');
  if (!outbox.exists) {
    outbox.create({ intermediates: true });
  }
  const staged: string[] = [];
  for (const asset of assets) {
    if (!asset.uri || !asset.name) continue;
    const source = new File(asset.uri);
    const target = new File(outbox, asset.name);
    if (target.exists) {
      target.delete();
    }
    source.copy(target);
    const expected = asset.size ?? target.size;
    for (let waited = 0; target.size !== expected && waited < 5000; waited += 50) {
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    if (target.size !== expected) {
      throw new Error(`${asset.name} was not readable from the picker`);
    }
    staged.push(decodeURIComponent(target.uri.replace('file://', '')));
  }
  return staged;
}

interface ActionDeps {
  backendRef: { current: Backend | null };
  load: (backend: Backend) => Promise<void>;
  applySaved: (saved: SavedAddress[]) => void;
  savedRef: { current: SavedAddress[] };
  setBusy: (busy: boolean) => void;
  setError: (message: string | null) => void;
  setView: (view: 'devices' | 'transfers') => void;
  setTrust: (trust: TrustedPeer[]) => void;
  quicPort: number | undefined;
}

export function useActions({
  backendRef,
  load,
  applySaved,
  savedRef,
  setBusy,
  setError,
  setView,
  setTrust,
  quicPort,
}: ActionDeps) {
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

  const persistSaved = useCallback(
    async (saved: SavedAddress[]) => {
      applySaved(saved);
      await writeSaved(saved);
    },
    [applySaved],
  );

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
        const paths = await stageForSend(picked.assets);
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
            setTrust(trust);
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
          : quicPort ?? 53320,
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
    [persistSaved, quicPort],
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
        if (patch.policy) {
          await persistPolicy(patch.policy);
        }
      });
    },
    [guard, run],
  );

  const clearHistory = useCallback(
    async () => guard(async () => run((backend) => backend.clearHistory())),
    [guard, run],
  );

  return {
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
  };
}
