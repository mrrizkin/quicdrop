/**
 * Where received files end up.
 *
 * The engine writes where it can resume a partial file, which on mobile is the app's own
 * storage. A finished download then goes somewhere the user can reach. Three targets:
 *
 * - `downloads` (default): `Download/QuicDrop` through MediaStore, published after the transfer;
 * - `folder`: a folder chosen with the system picker, moved into through its storage-access
 *   framework grant;
 * - `direct`: a path the user typed, written by the engine itself because the app holds
 *   all-files access. Nothing is moved afterwards, so a transfer never occupies space twice.
 */

import AsyncStorage from '@react-native-async-storage/async-storage';
import { Directory, File } from 'expo-file-system';
import { requireNativeModule } from 'expo-modules-core';
import { Platform } from 'react-native';

const TARGET_KEY = 'quicdrop.savetarget.v2';

export type SaveTarget =
  | { kind: 'downloads' }
  | { kind: 'folder'; uri: string; label: string }
  | { kind: 'direct'; path: string; label: string; sandbox: string };

interface DownloadsModule {
  publish(path: string, name: string): Promise<string>;
  resolveDownload(name: string): Promise<string | null>;
  shareDownload(uri: string, name: string): Promise<void>;
}

interface StorageModule {
  hasAllFilesAccess(): Promise<boolean>;
  requestAllFilesAccess(): Promise<void>;
}

const DEFAULT_TARGET: SaveTarget = { kind: 'downloads' };

let cached: SaveTarget | null = null;
let loaded = false;

/** The platform module, when it is a platform that publishes finished downloads. */
function nativeModule<T>(): T | null {
  if (Platform.OS !== 'android') return null;
  try {
    return requireNativeModule<T>('Quicdrop');
  } catch {
    return null;
  }
}

function downloads(): DownloadsModule | null {
  const module = nativeModule<DownloadsModule>();
  return module && typeof module.publish === 'function' ? module : null;
}

function storage(): StorageModule | null {
  const module = nativeModule<StorageModule>();
  return module && typeof module.hasAllFilesAccess === 'function' ? module : null;
}

/** True where the app can write a folder the user picked without extra rights. */
export function supportsFolderPicker(): boolean {
  return Platform.OS === 'android';
}

/** True where the app can ask for all-files access and write a typed path directly. */
export function supportsDirectPath(): boolean {
  return Platform.OS === 'android';
}

export async function hasAllFilesAccess(): Promise<boolean> {
  const module = storage();
  if (!module) return false;
  return module.hasAllFilesAccess().catch(() => false);
}

export async function requestAllFilesAccess(): Promise<void> {
  await storage()?.requestAllFilesAccess().catch(() => undefined);
}

export async function loadSaveTarget(): Promise<SaveTarget> {
  if (loaded) return cached ?? DEFAULT_TARGET;
  loaded = true;
  try {
    const raw = await AsyncStorage.getItem(TARGET_KEY);
    const stored = raw ? (JSON.parse(raw) as SaveTarget) : null;
    // Rows written by an older build kept the "primary:" volume prefix.
    cached =
      stored && stored.kind === 'folder'
        ? { ...stored, label: stored.label.replace(/^[^:]*:/, '') }
        : stored;
  } catch {
    cached = null;
  }
  return cached ?? DEFAULT_TARGET;
}

export async function setSaveTarget(target: SaveTarget | null): Promise<void> {
  cached = target ?? DEFAULT_TARGET;
  loaded = true;
  try {
    if (target && target.kind !== 'downloads') {
      await AsyncStorage.setItem(TARGET_KEY, JSON.stringify(target));
    } else {
      await AsyncStorage.removeItem(TARGET_KEY);
    }
  } catch {
    // Persistence is best-effort; the choice still applies to this session.
  }
}

/** Opens the system folder picker and remembers the answer. Null when the user cancels. */
export async function chooseSaveFolder(): Promise<SaveTarget | null> {
  let directory: Directory;
  try {
    directory = await Directory.pickDirectoryAsync();
  } catch (cause) {
    // Back in the system picker is an answer, not a failure to report.
    const message = cause instanceof Error ? cause.message : String(cause);
    if (/cancel/i.test(message)) return null;
    throw cause;
  }
  const target: SaveTarget = {
    kind: 'folder',
    uri: directory.uri,
    // A storage-access-framework name arrives as "primary:Documents".
    label: directory.name.replace(/^[^:]*:/, '') || 'Chosen folder',
  };
  await setSaveTarget(target);
  return target;
}

/** Remembers a path the engine should write into, and where it wrote before. */
export async function useDirectPath(path: string, sandbox: string): Promise<SaveTarget> {
  const target: SaveTarget = { kind: 'direct', path, label: path, sandbox };
  await setSaveTarget(target);
  return target;
}

/** What the sheets call the destination. */
export function saveFolderLabel(): string {
  if (cached && cached.kind !== 'downloads') return cached.label;
  return Platform.OS === 'ios' ? 'the QuicDrop folder' : 'Download/QuicDrop';
}

/** Where the engine should write: the sandbox, or the typed folder in direct mode. */
export function engineOutDir(sandbox: string): string {
  if (cached?.kind === 'direct') return cached.path;
  return sandbox;
}

/** The sandbox the engine used before direct mode, so it can be restored. */
export function rememberedSandbox(fallback: string): string {
  return cached?.kind === 'direct' ? cached.sandbox : fallback;
}

/** The published file for [name], if it is already where the user can find it. */
async function publishedUri(name: string): Promise<string | null> {
  const target = await loadSaveTarget();
  if (target.kind === 'folder') {
    try {
      const entries = new Directory(target.uri).list();
      const match = entries.find((entry) => entry instanceof File && entry.name === name);
      return match instanceof File ? match.uri : null;
    } catch {
      return null;
    }
  }
  if (target.kind === 'direct') {
    // The engine wrote it, so a plain file uri is the answer.
    return `file://${target.path.replace(/\/+$/, '')}/${name}`;
  }
  return downloads()?.resolveDownload(name).catch(() => null) ?? null;
}

/**
 * Moves one finished file out of the sandbox. Returns false when the platform keeps the file
 * where the daemon wrote it, which is the case for direct paths and for iOS.
 */
export async function publishReceived(directory: string, name: string): Promise<boolean> {
  const target = await loadSaveTarget();
  if (target.kind === 'direct') return true;

  const path = `${directory.replace(/\/+$/, '')}/${name}`;

  if (target.kind === 'folder') {
    const folder = new Directory(target.uri);
    // A newer transfer with the same name replaces the older copy.
    for (const entry of folder.list()) {
      if (entry instanceof File && entry.name === name) entry.delete();
    }
    // expo-file-system wants a URI, while the engine reports a plain path.
    const file = new File(`file://${path}`);
    await file.move(folder);
    return true;
  }

  const module = downloads();
  if (!module) return false;
  await module.publish(path, name);
  return true;
}

/** Shares a delivered file through the system chooser. */
export async function sharePublished(name: string): Promise<boolean> {
  const module = downloads();
  if (!module) return false;
  const uri = await publishedUri(name);
  if (!uri) return false;
  await module.shareDownload(uri, name);
  return true;
}
