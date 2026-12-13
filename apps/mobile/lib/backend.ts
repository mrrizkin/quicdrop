/** Starts the in-process Rust daemon on device, or falls back to the demo stand-in. */

import { Directory, Paths } from 'expo-file-system';
import { requireNativeModule, type NativeModule } from 'expo-modules-core';

import { HttpBackend, type Backend } from './api';
import { loadSaveTarget } from './downloads';
import { loadPolicy } from './state/persistence';
import { DemoBackend } from './demo';
import { ensureNotificationPermission } from './notifications';

interface QuicdropNativeModule extends NativeModule {
  start(configJson: string): Promise<string>;
  stop(): Promise<void>;
}

interface StartResult {
  addr: string;
  token: string;
  outDir: string;
}

function nativeModule(): QuicdropNativeModule | null {
  try {
    return requireNativeModule<QuicdropNativeModule>('Quicdrop');
  } catch {
    return null;
  }
}

/** The daemon writes received files straight into the app's documents directory. */
export function downloadDirectory(): string {
  const dir = new Directory(Paths.document, 'QuicDrop');
  if (!dir.exists) {
    dir.create({ intermediates: true });
  }
  return dir.uri.replace('file://', '');
}

/** Identity, trust, and daemon metadata live beside the downloads, inside the sandbox. */
export function stateDirectory(): string {
  const dir = new Directory(Paths.document, 'QuicDropState');
  if (!dir.exists) {
    dir.create({ intermediates: true });
  }
  return dir.uri.replace('file://', '');
}

let current: Backend | null = null;
let opening: Promise<Backend> | null = null;

export async function createBackend(options?: { name?: string; policy?: string }): Promise<Backend> {
  if (current) return current;
  if (opening) return opening;
  opening = openBackend(options).finally(() => {
    opening = null;
  });
  return opening;
}

async function openBackend(options?: { name?: string; policy?: string }): Promise<Backend> {
  const native = nativeModule();
  let backend: Backend;
  if (native) {
    // A foreground service needs a visible notification, so ask before it starts.
    await ensureNotificationPermission().catch(() => undefined);
    const outDir = downloadDirectory();
    const stored = await loadPolicy();
    const config = {
      outDir,
      // An empty name lets the engine mint and remember a name like "Brave Otter".
      name: options?.name || '',
      policy: options?.policy || stored || 'ask',
      configDir: stateDirectory(),
    };
    const raw = await native.start(JSON.stringify(config));
    const parsed = JSON.parse(raw) as StartResult;
    backend = new HttpBackend(`http://${parsed.addr}`, parsed.token, parsed.outDir || outDir);
    // A typed path is the engine's own out_dir, so it has to be re-applied after every start.
    const target = await loadSaveTarget();
    if (target.kind === 'direct') {
      await backend.patchConfig({ out_dir: target.path }).catch(() => undefined);
    }
  } else if (__DEV__) {
    // A development build without the native module still runs, so the screens can be worked on.
    backend = new DemoBackend(downloadDirectory());
  } else {
    throw new Error('this build is missing the QuicDrop engine');
  }
  current = backend;
  return backend;
}

export async function stopBackend(): Promise<void> {
  const native = nativeModule();
  if (native) {
    await native.stop().catch(() => undefined);
  }
  current = null;
}

export function backendKind(backend: Backend): string {
  return backend.kind;
}
