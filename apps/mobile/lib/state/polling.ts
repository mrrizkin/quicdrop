/** Backend creation and the polling loop that keeps the screens current. */

import { useEffect } from 'react';
import { AppState } from 'react-native';

import type { Backend } from '../api';
import { createBackend } from '../backend';
import type { SavedAddress } from '../types';
import { loadSaved } from './persistence';

export const FAST_POLL = 900;
export const SLOW_POLL = 2600;

interface PollingDeps {
  backendRef: { current: Backend | null };
  activeRef: { current: number };
  load: (backend: Backend) => Promise<void>;
  onSaved: (saved: SavedAddress[]) => void;
  onDemo: (demo: boolean) => void;
  onError: (message: string) => void;
}

export function usePolling({ backendRef, activeRef, load, onSaved, onDemo, onError }: PollingDeps) {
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
          onError(cause instanceof Error ? cause.message : String(cause));
        } finally {
          running = false;
        }
      }
      const delay = activeRef.current > 0 ? FAST_POLL : SLOW_POLL;
      if (alive) timer = setTimeout(tick, delay);
    };

    (async () => {
      const saved = await loadSaved();
      if (saved && alive) {
        onSaved(saved);
      }
      try {
        const backend = await createBackend();
        if (!alive) return;
        backendRef.current = backend;
        onDemo(backend.kind === 'demo');
        await load(backend);
      } catch (cause) {
        if (alive) onError(cause instanceof Error ? cause.message : String(cause));
      }
      if (alive) timer = setTimeout(tick, SLOW_POLL);
    })();

    return () => {
      alive = false;
      if (timer) clearTimeout(timer);
    };
  }, [load, onDemo, onError, onSaved]);
}
