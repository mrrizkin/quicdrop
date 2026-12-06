import { Ionicons } from '@expo/vector-icons';
import { StatusBar } from 'expo-status-bar';
import { useState } from 'react';
import { Pressable, ScrollView, StyleSheet, Text, View } from 'react-native';
import { SafeAreaProvider, useSafeAreaInsets } from 'react-native-safe-area-context';

import { DeviceList, TrustedList } from './components/DeviceList';
import { TransferList } from './components/TransferList';
import {
  AddDeviceSheet,
  ApprovalSheet,
  DeviceSheet,
  LinkSheet,
  SettingsSheet,
  TransferSheet,
} from './components/sheets';
import { Avatar, Button, IconButton, Segmented } from './components/ui';
import { filePhase, phaseLabel, shortId, transferPhase, transferTitle } from './lib/format';
import { QuicdropProvider, useQuicdrop, type DeviceRow } from './lib/state';
import { radius, space, type, usePalette, type Palette } from './lib/theme';
import type { TransferView } from './lib/types';

export default function App() {
  return (
    <SafeAreaProvider>
      <QuicdropProvider>
        <Shell />
      </QuicdropProvider>
    </SafeAreaProvider>
  );
}

type SheetKind = 'device' | 'add' | 'settings' | 'link' | 'transfer' | null;

function Shell() {
  const palette = usePalette();
  const insets = useSafeAreaInsets();
  const q = useQuicdrop();

  const [sheet, setSheet] = useState<SheetKind>(null);
  const [device, setDevice] = useState<DeviceRow | null>(null);
  const [transfer, setTransfer] = useState<TransferView | null>(null);

  const approval = q.approvals[0] ?? null;
  const close = () => setSheet(null);

  return (
    <View style={{ flex: 1, backgroundColor: palette.bg }}>
      <StatusBar style={palette.dark ? 'light' : 'dark'} />

      <View style={{ paddingTop: insets.top + 6, paddingHorizontal: space.lg }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 12, paddingBottom: space.md }}>
          <Avatar
            name={q.status?.name ?? 'Q'}
            seed={q.status?.device_id ?? 'quicdrop'}
            size={44}
            palette={palette}
          />
          <View style={{ flex: 1, minWidth: 0 }}>
            <Text style={{ fontSize: type.title, fontWeight: '700', color: palette.text }} numberOfLines={1}>
              {q.status?.name || 'QuicDrop'}
            </Text>
            <Text style={{ fontSize: type.small, color: palette.textMuted }} numberOfLines={1}>
              {q.status?.short_id ? `id ${q.status.short_id}` : 'starting…'}
              {q.activeCount > 0 ? ` · ${q.activeCount} transfer${q.activeCount > 1 ? 's' : ''} active` : ''}
            </Text>
          </View>
          <IconButton
            icon="settings-outline"
            accessibilityLabel="Settings"
            palette={palette}
            size={44}
            onPress={() => setSheet('settings')}
          />
        </View>

        <Segmented
          palette={palette}
          value={q.view}
          onChange={(value) => q.setView(value as 'devices' | 'transfers')}
          options={[
            { value: 'devices', label: 'Devices', badge: q.devices.length },
            { value: 'transfers', label: 'Transfers', badge: q.transfers.length },
          ]}
        />

        {q.error ? (
          <Pressable
            accessibilityRole="button"
            accessibilityLabel="Dismiss error"
            onPress={q.clearError}
            style={{
              flexDirection: 'row',
              alignItems: 'flex-start',
              gap: 8,
              marginTop: space.md,
              padding: 12,
              borderRadius: radius.md,
              backgroundColor: palette.dangerSoft,
            }}
          >
            <Ionicons name="alert-circle" size={16} color={palette.danger} />
            <Text style={{ flex: 1, fontSize: type.small, color: palette.danger }}>{q.error}</Text>
            <Ionicons name="close" size={15} color={palette.danger} />
          </Pressable>
        ) : null}
      </View>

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
          <>
            <DeviceList
              devices={q.devices}
              palette={palette}
              onAdd={() => setSheet('add')}
              onSelect={(picked) => {
                setDevice(picked);
                setSheet('device');
              }}
            />
            <TrustedList palette={palette} peers={q.trust} onForget={q.forget} />
            {q.demo ? (
              <Text style={{ fontSize: type.tiny, color: palette.textFaint, textAlign: 'center' }}>
                Demo engine: this build has no native module, so transfers are simulated.
              </Text>
            ) : null}
          </>
        ) : (
          <TransferList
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
        <View
          pointerEvents="box-none"
          style={{ position: 'absolute', left: 0, right: 0, bottom: insets.bottom + 18, alignItems: 'center' }}
        >
          <View
            style={{
              flexDirection: 'row',
              alignItems: 'center',
              gap: 10,
              backgroundColor: palette.surface,
              borderRadius: 30,
              paddingHorizontal: 6,
              paddingVertical: 6,
              borderWidth: StyleSheet.hairlineWidth,
              borderColor: palette.border,
              shadowColor: '#000',
              shadowOpacity: palette.dark ? 0.4 : 0.12,
              shadowRadius: 16,
              shadowOffset: { width: 0, height: 6 },
              elevation: 6,
            }}
          >
            <Pressable
              accessibilityRole="button"
              accessibilityLabel="Add device by address"
              onPress={() => setSheet('add')}
              style={({ pressed }) => ({
                flexDirection: 'row',
                alignItems: 'center',
                gap: 7,
                paddingHorizontal: 16,
                paddingVertical: 10,
                borderRadius: 24,
                backgroundColor: pressed ? palette.accentSoft : 'transparent',
              })}
            >
              <Ionicons name="add" size={18} color={palette.accent} />
              <Text style={{ fontSize: type.body, fontWeight: '600', color: palette.accent }}>
                Add device
              </Text>
            </Pressable>
          </View>
        </View>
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
          outDir={q.config?.out_dir ?? q.status?.out_dir ?? ''}
          onRespond={(accept, remember) => void q.respond(approval.id, accept, remember)}
        />
      ) : null}
    </View>
  );
}
