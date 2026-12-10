/** The Android 13 runtime permission that lets the transfer notification show up at all. */

import { PermissionsAndroid, Platform } from 'react-native';

export async function ensureNotificationPermission(): Promise<boolean> {
  if (Platform.OS !== 'android') return false;

  const version = Number(Platform.Version);
  if (Number.isNaN(version) || version < 33) return true;

  const permission = PermissionsAndroid.PERMISSIONS.POST_NOTIFICATIONS;
  if (await PermissionsAndroid.check(permission)) return true;
  const result = await PermissionsAndroid.request(permission);
  return result === PermissionsAndroid.RESULTS.GRANTED;
}
