/** Persisted saved addresses, stored as one JSON blob. */

import AsyncStorage from '@react-native-async-storage/async-storage';

import type { SavedAddress } from '../types';

export const SAVED_KEY = 'quicdrop.saved.v1';

export async function loadSaved(): Promise<SavedAddress[] | null> {
  try {
    const raw = await AsyncStorage.getItem(SAVED_KEY);
    return raw ? (JSON.parse(raw) as SavedAddress[]) : null;
  } catch {
    // A corrupt preferences blob falls back to an empty list.
    return null;
  }
}

export async function persistSaved(saved: SavedAddress[]): Promise<void> {
  try {
    await AsyncStorage.setItem(SAVED_KEY, JSON.stringify(saved));
  } catch {
    // Persistence is best-effort; the list still works for this session.
  }
}
