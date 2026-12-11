/**
 * Where received files end up.
 *
 * The engine writes where it can resume a partial file, which on mobile is the app's own
 * storage. A finished download is then moved somewhere the user can actually reach:
 *
 * - the default, `Download/QuicDrop`, published through MediaStore on Android and exposed as
 *   the app's Documents folder on iOS;
 * - or a folder the user picked. On Android that is a storage-access-framework tree the app
 *   keeps permission for, so the choice survives a restart.
 *
 * A file is moved, not copied, so a transfer never occupies the space twice.
 */

import AsyncStorage from '@react-native-async-storage/async-storage';
import { Directory, File } from 'expo-file-system';
import { requireNativeModule } from 'expo-modules-core';
import { Platform } from 'react-native';

const FOLDER_KEY = 'quicdrop.savefolder.v1';

export interface SaveFolder {
  uri: string;
  label: string;
}

interface DownloadsModule {
  publish(path: string, name: string): Promise<string>;
  resolveDownload(name: string): Promise<string | null>;
  shareDownload(uri: string, name: string): Promise<void>;
}

let cached: SaveFolder | null = null;
let loaded = false;

function native(): DownloadsModule | null {
  if (Platform.OS !== 'android') return null;
  try {
    const module = requireNativeModule<DownloadsModule>('Quicdrop');
    return typeof module.publish === 'function' ? module : null;
  } catch {
    return null;
  }
}

/** True while finished files go to the shared Download folder the platform provides. */
export function deliversToDownloads(): boolean {
  return Platform.OS === 'android';
}

/** False where the app cannot keep a foreign folder across restarts. */
export function supportsCustomFolder(): boolean {
  return Platform.OS === 'android';
}

export async function loadSaveFolder(): Promise<SaveFolder | null> {
  if (loaded) return cached;
  loaded = true;
  try {
    const raw = await AsyncStorage.getItem(FOLDER_KEY);
    const stored = raw ? (JSON.parse(raw) as SaveFolder) : null;
    // Rows written by an older build kept the "primary:" volume prefix.
    cached = stored ? { ...stored, label: stored.label.replace(/^[^:]*:/, '') } : null;
  } catch {
    cached = null;
  }
  return cached;
}

export async function setSaveFolder(folder: SaveFolder | null): Promise<void> {
  cached = folder;
  loaded = true;
  try {
    if (folder) await AsyncStorage.setItem(FOLDER_KEY, JSON.stringify(folder));
    else await AsyncStorage.removeItem(FOLDER_KEY);
  } catch {
    // Persistence is best-effort; the choice still applies to this session.
  }
}

/** Opens the system folder picker and remembers the answer. Null when the user cancels. */
export async function chooseSaveFolder(): Promise<SaveFolder | null> {
  const directory = await Directory.pickDirectoryAsync();
  if (!directory) return null;
  const folder: SaveFolder = {
    uri: directory.uri,
    // A storage-access-framework name arrives as "primary:Documents".
    label: directory.name.replace(/^[^:]*:/, '') || 'Chosen folder',
  };
  await setSaveFolder(folder);
  return folder;
}

/** What the sheets call the destination: the shared folder or the picked one. */
export function saveFolderLabel(): string {
  if (cached) return cached.label;
  return Platform.OS === 'ios' ? 'the QuicDrop folder' : 'Download/QuicDrop';
}

/** The published file for [name], if it is already where the user can find it. */
async function publishedUri(name: string): Promise<string | null> {
  await loadSaveFolder();
  if (cached) {
    try {
      const entries = new Directory(cached.uri).list();
      const match = entries.find((entry) => entry instanceof File && entry.name === name);
      return match instanceof File ? match.uri : null;
    } catch {
      return null;
    }
  }
  const module = native();
  if (!module) return null;
  return module.resolveDownload(name).catch(() => null);
}

/**
 * Moves one finished file out of the sandbox. Returns false when the platform keeps the file
 * where the daemon wrote it.
 */
export async function publishReceived(directory: string, name: string): Promise<boolean> {
  const path = `${directory.replace(/\/+$/, '')}/${name}`;
  await loadSaveFolder();

  if (cached) {
    const target = new Directory(cached.uri);
    // A newer transfer with the same name replaces the older copy.
    for (const entry of target.list()) {
      if (entry instanceof File && entry.name === name) entry.delete();
    }
    // expo-file-system wants a URI, while the engine reports a plain path.
    const file = new File(path.startsWith('file://') ? path : `file://${path}`);
    await file.move(target);
    return true;
  }

  const module = native();
  if (!module) return false;
  await module.publish(path, name);
  return true;
}

/** Shares a delivered file through the system chooser. False when it is still in the sandbox. */
export async function sharePublished(name: string): Promise<boolean> {
  const module = native();
  if (!module) return false;
  const uri = await publishedUri(name);
  if (!uri) return false;
  await module.shareDownload(uri, name);
  return true;
}
