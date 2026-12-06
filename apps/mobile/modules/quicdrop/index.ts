/**
 * Native entry point of the QuicDrop module.
 *
 * The JavaScript layer starts the daemon through this module and then talks plain loopback
 * HTTP, so this surface stays deliberately small.
 */
import { requireNativeModule } from 'expo-modules-core';

export interface QuicdropConfig {
  outDir: string;
  name: string;
  policy: 'ask' | 'auto' | 'deny';
  configDir?: string;
}

export interface QuicdropDaemon {
  addr: string;
  token: string;
  outDir: string;
}

export interface QuicdropNativeModule {
  start(configJson: string): Promise<string>;
  stop(): Promise<void>;
}

export const Quicdrop = requireNativeModule<QuicdropNativeModule>('Quicdrop');

export async function startDaemon(config: QuicdropConfig): Promise<QuicdropDaemon> {
  const raw = await Quicdrop.start(JSON.stringify(config));
  return JSON.parse(raw) as QuicdropDaemon;
}

export function stopDaemon(): Promise<void> {
  return Quicdrop.stop();
}
