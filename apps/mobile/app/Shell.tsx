/** Screen state, the sheet that is open, and the sheets themselves. */

import { Ionicons } from '@expo/vector-icons';
import * as Sharing from 'expo-sharing';
import { StatusBar } from 'expo-status-bar';
import { useEffect, useState } from 'react';
import { Alert, Pressable, ScrollView, Text, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import {
  AddDeviceSheet,
  ApprovalSheet,
  DeviceSheet,
  LinkSheet,
  SettingsSheet,
  TransferSheet,
} from '../components/sheets';
import { Button } from '../components/ui';
import { loadSaveTarget, sharePublished } from '../lib/downloads';
import { filePhase, phaseLabel, shortId, transferPhase, transferTitle } from '../lib/format';
import { useQuicdrop, type DeviceRow } from '../lib/state';
import { space, type, usePalette } from '../lib/theme';
import type { TransferView } from '../lib/types';
import { AddDeviceFab } from './AddDeviceFab';
import { DevicesScreen } from './DevicesScreen';
import { Header } from './Header';
import { TransfersScreen } from './TransfersScreen';

type SheetKind = 'device' | 'add' | 'settings' | 'link' | 'transfer' | null;

export function Shell() {
  const palette = usePalette();
  const insets = useSafeAreaInsets();
  const q = useQuicdrop();

  // The sheets name the destination before any transfer finishes.
  useEffect(() => {
    void loadSaveTarget();
  }, []);

  const [sheet, setSheet] = useState<SheetKind>(null);
  const [device, setDevice] = useState<DeviceRow | null>(null);
  const [transfer, setTransfer] = useState<TransferView | null>(null);

  /** A received file is only useful once the phone can open or forward it. */
  const shareReceived = async (name: string) => {
    // Android moved the file to Download/QuicDrop, so the chooser gets its content uri.
    if (await sharePublished(name).catch(() => false)) return;
    const dir = q.config?.out_dir ?? q.status?.out_dir;
    if (!dir) return;
    try {
      if (!(await Sharing.isAvailableAsync())) return;
      const path = `${dir.replace(/\/+$/, '')}/${name}`;
      await Sharing.shareAsync(path.startsWith('file://') ? path : `file://${path}`, {
        mimeType: 'application/octet-stream',
      });
    } catch (cause) {
      Alert.alert('Cannot share this file', cause instanceof Error ? cause.message : String(cause));
    }
  };

  const approval = q.approvals[0] ?? null;
  const close = () => setSheet(null);

  return (
    <View style={{ flex: 1, backgroundColor: palette.bg }}>
      <StatusBar style={palette.dark ? 'light' : 'dark'} />

      <Header palette={palette} q={q} onOpenSettings={() => setSheet('settings')} />

      <ScrollView
        contentContainerStyle={{
          padding: space.lg,
          paddingTop: space.md,
          paddingBottom: insets.bottom + (q.view === 'devices' ? 96 : 40),
          gap: space.lg,
        }}
        showsVerticalScrollIndicator={false}
      >
        {q.view === 'devices' ? (
          <DevicesScreen
            devices={q.devices}
            palette={palette}
            trust={q.trust}
            demo={q.demo}
            onAdd={() => setSheet('add')}
            onSelect={(picked) => {
              setDevice(picked);
              setSheet('device');
            }}
            onForget={q.forget}
          />
        ) : (
          <TransfersScreen
            transfers={q.transfers}
            palette={palette}
            onCancel={(id) => void q.cancel(id)}
            onOpen={(picked) => {
              setTransfer(picked);
              setSheet('transfer');
            }}
          />
        )}
      </ScrollView>

      {q.view === 'devices' ? (
        <AddDeviceFab palette={palette} insetsBottom={insets.bottom} onPress={() => setSheet('add')} />
      ) : null}

      <DeviceSheet
        device={device}
        palette={palette}
        visible={sheet === 'device'}
        capturedLabel={device?.captured ? shortId(device.captured.deviceId) : undefined}
        onClose={close}
        onSendFiles={() => {
          const target = device;
          close();
          if (target) void q.sendFiles(target);
        }}
        onRemove={() => {
          const target = device;
          close();
          if (target) void q.removeAddress(target.addr);
        }}
        onLink={() => setSheet('link')}
      />

      <AddDeviceSheet
        visible={sheet === 'add'}
        palette={palette}
        defaultPort={q.status?.quic_port ?? 53320}
        onClose={close}
        onSubmit={async (addr, label, port) => q.addAddress(addr, label, port)}
      />

      <LinkSheet
        visible={sheet === 'link'}
        palette={palette}
        device={device}
        onClose={close}
        onLink={async (label) => {
          if (!device?.captured) return;
          await q.linkAddress(device.addr, device.captured.deviceId, device.captured.platform, label);
        }}
      />

      <SettingsSheet
        visible={sheet === 'settings'}
        palette={palette}
        status={q.status}
        config={q.config}
        trust={q.trust}
        onClose={close}
        onSave={async (patch) => {
          await q.patchConfig(patch);
        }}
        onOutDir={async (dir) => {
          await q.patchConfig({ outDir: dir });
        }}
        onClearHistory={() => void q.clearHistory()}
        onForget={(deviceId) => void q.forget(deviceId)}
      />

      <TransferSheet
        visible={sheet === 'transfer' && transfer !== null}
        palette={palette}
        title={transfer ? transfer.peer_name : ''}
        subtitle={
          transfer
            ? `${transferTitle(transfer)} · ${phaseLabel(transferPhase(transfer))}`
            : undefined
        }
        onClose={close}
      >
        {transfer ? (
          <View style={{ gap: 10 }}>
            {transfer.files.map((file) => {
              const phase = filePhase(file);
              return (
                <View key={file.name} style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
                  <Ionicons
                    name={
                      phase === 'done'
                        ? 'checkmark-circle'
                        : phase === 'failed'
                          ? 'alert-circle'
                          : phase === 'active'
                            ? 'cloud-download-outline'
                            : 'ellipse-outline'
                    }
                    size={15}
                    color={
                      phase === 'done'
                        ? palette.success
                        : phase === 'failed'
                          ? palette.danger
                          : palette.textMuted
                    }
                  />
                  <Text numberOfLines={2} style={{ flex: 1, fontSize: type.small, color: palette.text }}>
                    {file.name}
                  </Text>
                  <Text style={{ fontSize: type.tiny, color: palette.textMuted }}>{file.size}</Text>
                  {transfer.direction === 'in' && phase === 'done' ? (
                    <Pressable
                      hitSlop={10}
                      accessibilityLabel={`Share ${file.name}`}
                      onPress={() => void shareReceived(file.name)}
                    >
                      <Ionicons name="share-outline" size={17} color={palette.textMuted} />
                    </Pressable>
                  ) : null}
                </View>
              );
            })}
            <View style={{ flexDirection: 'row', gap: 8, marginTop: 6 }}>
              {transfer.status === 'active' ? (
                <Button
                  label="Cancel transfer"
                  variant="danger"
                  compact
                  onPress={() => {
                    void q.cancel(transfer.id);
                    close();
                  }}
                  palette={palette}
                />
              ) : null}
            </View>
          </View>
        ) : null}
      </TransferSheet>

      {approval ? (
        <ApprovalSheet
          approval={approval}
          palette={palette}
          onRespond={(accept, remember) => void q.respond(approval.id, accept, remember)}
        />
      ) : null}
    </View>
  );
}
