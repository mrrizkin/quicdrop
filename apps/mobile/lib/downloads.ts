/**
 * Received files leave the app sandbox.
 *
 * The engine writes where it can resume a partial file, which on Android is the app's own
 * storage. A finished download is then published to Download/QuicDrop through MediaStore, so a
 * file manager, a USB cable or any other app can see it. iOS keeps the files in the app's
 * Documents directory, which the Files app exposes because Info.plist says so.
 */

import { requireNativeModule } from 'expo-modules-core';
import { Platform } from 'react-native';

interface DownloadsModule {
  publish(path: string, name: string): Promise<string>;
  resolveDownload(name: string): Promise<string | null>;
  shareDownload(uri: string, name: string): Promise<void>;
}

function native(): DownloadsModule | null {
  if (Platform.OS !== 'android') return null;
  try {
    const module = requireNativeModule<DownloadsModule>('Quicdrop');
    return typeof module.publish === 'function' ? module : null;
  } catch {
    return null;
  }
}

/** Android only: whether finished files go to the shared Download folder. */
export function deliversToDownloads(): boolean {
  return native() !== null;
}

/**
 * Moves one finished file out of the sandbox. Returns false when the platform keeps the file
 * where the daemon wrote it.
 */
export async function publishReceived(directory: string, name: string): Promise<boolean> {
  const module = native();
  if (!module) return false;
  const path = `${directory.replace(/\/+$/, '')}/${name}`;
  await module.publish(path, name);
  return true;
}

/** Shares a published file through the system chooser. False when the file is still local. */
export async function sharePublished(name: string): Promise<boolean> {
  const module = native();
  if (!module) return false;
  const uri = await module.resolveDownload(name).catch(() => null);
  if (!uri) return false;
  await module.shareDownload(uri, name);
  return true;
}
