/** Bottom sheets: device actions, add address, settings, incoming approval, linking. */

import { Ionicons } from '@expo/vector-icons';
import * as Clipboard from 'expo-clipboard';
import * as Haptics from 'expo-haptics';
import { useEffect, useMemo, useState } from 'react';
import {
  Pressable,
  ScrollView,
  StyleSheet,
  Switch,
  Text,
  TextInput,
  View,
} from 'react-native';

import {
  filePhase,
  fmtBytes,
  shortId,
  timeAgo,
} from '../lib/format';
import type { ApprovalView, ConfigView, Policy, Status, TrustedPeer } from '../lib/types';
import type { DeviceRow } from '../lib/state';
import { radius, space, type, type Palette } from '../lib/theme';
import { Avatar, Button, Pill, Sheet } from './ui';

function inputStyle(palette: Palette) {
  return {
    backgroundColor: palette.surface,
    borderWidth: 1,
    borderColor: palette.border,
    borderRadius: radius.md,
    paddingHorizontal: 14,
    paddingVertical: 12,
    fontSize: type.body,
    color: palette.text,
  } as const;
}

function Label({ children, palette }: { children: string; palette: Palette }) {
  return (
    <Text style={{ fontSize: type.small, color: palette.textMuted, marginBottom: 6, fontWeight: '500' }}>
      {children}
    </Text>
  );
}

function Choice<T extends string | number>({
  options,
  value,
  onChange,
  palette,
}: {
  options: { value: T; label: string }[];
  value: T;
  onChange: (value: T) => void;
  palette: Palette;
}) {
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
      {options.map((option) => {
        const active = option.value === value;
        return (
          <Pressable
            key={String(option.value)}
            accessibilityRole="radio"
            accessibilityState={{ selected: active }}
            onPress={() => {
              void Haptics.selectionAsync();
              onChange(option.value);
            }}
            style={{
              paddingHorizontal: 14,
              paddingVertical: 9,
              borderRadius: radius.sm,
              borderWidth: 1,
              borderColor: active ? palette.accent : palette.border,
              backgroundColor: active ? palette.accentSoft : palette.surface,
            }}
          >
            <Text
              style={{
                fontSize: type.small,
                fontWeight: active ? '600' : '500',
                color: active ? palette.accent : palette.textMuted,
              }}
            >
              {option.label}
            </Text>
          </Pressable>
        );
      })}
    </View>
  );
}

function Row({
  icon,
  label,
  value,
  palette,
  onPress,
  tone,
}: {
  icon: keyof typeof Ionicons.glyphMap;
  label: string;
  value?: string;
  palette: Palette;
  onPress?: () => void;
  tone?: 'danger' | 'normal';
}) {
  const color = tone === 'danger' ? palette.danger : palette.text;
  return (
    <Pressable
      accessibilityRole={onPress ? 'button' : undefined}
      disabled={!onPress}
      onPress={onPress}
      style={({ pressed }) => ({
        flexDirection: 'row',
        alignItems: 'center',
        gap: 12,
        paddingVertical: 14,
        opacity: pressed ? 0.6 : 1,
      })}
    >
      <Ionicons name={icon} size={18} color={tone === 'danger' ? palette.danger : palette.textMuted} />
      <Text style={{ flex: 1, fontSize: type.body, color, fontWeight: '500' }}>{label}</Text>
      {value ? (
        <Text numberOfLines={1} style={{ fontSize: type.small, color: palette.textMuted, maxWidth: '55%' }}>
          {value}
        </Text>
      ) : null}
      {onPress ? <Ionicons name="chevron-forward" size={15} color={palette.textFaint} /> : null}
    </Pressable>
  );
}

export function DeviceSheet({
  device,
  palette,
  visible,
  onClose,
  onSendFiles,
  onRemove,
  onLink,
  capturedLabel,
}: {
  device: DeviceRow | null;
  palette: Palette;
  visible: boolean;
  onClose: () => void;
  onSendFiles: () => void;
  onRemove: () => void;
  onLink: () => void;
  capturedLabel?: string;
}) {
  if (!device) return null;
  return (
    <Sheet visible={visible} onClose={onClose} palette={palette} scroll={false}>
      <View style={{ alignItems: 'center', gap: 8, paddingBottom: space.lg }}>
        <Avatar name={device.name} seed={device.deviceId || device.addr} size={62} palette={palette} />
        <Text style={{ fontSize: type.h1, fontWeight: '700', color: palette.text }}>{device.name}</Text>
        <Text style={{ fontSize: type.small, color: palette.textMuted }}>{device.addr}</Text>
        <View style={{ flexDirection: 'row', gap: 6 }}>
          {device.trusted ? <Pill label="Trusted" tone="success" palette={palette} /> : null}
          <Pill
            label={device.saved ? (device.state === 'live' ? 'Saved · reachable' : 'Saved') : 'Nearby'}
            tone={device.state === 'lost' ? 'warning' : 'neutral'}
            palette={palette}
          />
          {device.platform ? <Pill label={device.platform} tone="neutral" palette={palette} /> : null}
        </View>
      </View>

      <Button label="Send files" icon="cloud-upload-outline" onPress={onSendFiles} palette={palette} />

      <View style={{ marginTop: space.md, backgroundColor: palette.surface, borderRadius: radius.lg, paddingHorizontal: space.lg }}>
        {device.saved && device.captured ? (
          <Row
            icon="link-outline"
            label="Link device identity"
            value={capturedLabel}
            palette={palette}
            onPress={onLink}
          />
        ) : null}
        {device.saved ? (
          <Row icon="trash-outline" label="Remove saved address" palette={palette} tone="danger" onPress={onRemove} />
        ) : null}
        <Row icon="information-circle-outline" label="Device id" value={device.deviceId ? shortId(device.deviceId) : 'not linked'} palette={palette} />
      </View>
      <Button label="Close" variant="ghost" onPress={onClose} palette={palette} style={{ marginTop: space.sm }} />
    </Sheet>
  );
}

export function AddDeviceSheet({
  visible,
  onClose,
  palette,
  defaultPort,
  onSubmit,
}: {
  visible: boolean;
  onClose: () => void;
  palette: Palette;
  defaultPort: number;
  onSubmit: (addr: string, label: string, port: string) => Promise<string | null>;
}) {
  const [addr, setAddr] = useState('');
  const [port, setPort] = useState(String(defaultPort || 53320));
  const [label, setLabel] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (visible) {
      setAddr('');
      setLabel('');
      setPort(String(defaultPort || 53320));
      setError(null);
    }
  }, [visible, defaultPort]);

  const submit = async () => {
    if (!addr.trim()) {
      setError('Enter a hostname or IP address.');
      return;
    }
    const numeric = Number(port);
    if (port.trim() && (!Number.isFinite(numeric) || numeric < 1 || numeric > 65535)) {
      setError('Port must be between 1 and 65535.');
      return;
    }
    setSaving(true);
    const result = await onSubmit(addr.trim(), label.trim(), port.trim());
    setSaving(false);
    if (result) {
      void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success);
      onClose();
    } else {
      setError('That address is already in the list.');
    }
  };

  return (
    <Sheet
      visible={visible}
      onClose={onClose}
      palette={palette}
      title="Add device"
      subtitle="Reach a device by hostname or IP when discovery cannot find it."
    >
      <View style={{ gap: space.md, paddingBottom: space.lg }}>
        <View>
          <Label palette={palette}>Address</Label>
          <TextInput
            value={addr}
            onChangeText={setAddr}
            placeholder="hostname or IP address"
            placeholderTextColor={palette.textFaint}
            autoCapitalize="none"
            autoCorrect={false}
            keyboardType="url"
            style={inputStyle(palette)}
          />
        </View>
        <View>
          <Label palette={palette}>Port</Label>
          <TextInput
            value={port}
            onChangeText={setPort}
            placeholder="53320"
            placeholderTextColor={palette.textFaint}
            keyboardType="number-pad"
            style={inputStyle(palette)}
          />
        </View>
        <View>
          <Label palette={palette}>Label (optional)</Label>
          <TextInput
            value={label}
            onChangeText={setLabel}
            placeholder="Shown in the device list"
            placeholderTextColor={palette.textFaint}
            maxLength={48}
            style={inputStyle(palette)}
          />
        </View>
        {error ? <Text style={{ color: palette.danger, fontSize: type.small }}>{error}</Text> : null}
      </View>
      <Button label="Add device" onPress={submit} palette={palette} loading={saving} />
      <Button label="Cancel" variant="ghost" onPress={onClose} palette={palette} />
    </Sheet>
  );
}

export function LinkSheet({
  visible,
  palette,
  device,
  onClose,
  onLink,
}: {
  visible: boolean;
  palette: Palette;
  device: DeviceRow | null;
  onClose: () => void;
  onLink: (label: string) => Promise<void>;
}) {
  const [label, setLabel] = useState('');
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (visible && device) setLabel(device.label || device.captured?.platform ? device.label : '');
  }, [visible, device]);

  if (!device?.captured) return null;

  return (
    <Sheet
      visible={visible}
      onClose={onClose}
      palette={palette}
      title="Link device identity"
      subtitle={`Pin the certificate fingerprint of ${device.addr} so transfers keep going to the same device.`}
    >
      <View style={{ gap: space.md, paddingBottom: space.lg }}>
        <Row icon="finger-print-outline" label="Fingerprint" value={shortId(device.captured.deviceId)} palette={palette} />
        <Row icon="hardware-chip-outline" label="Platform" value={device.captured.platform || 'unknown'} palette={palette} />
        <View>
          <Label palette={palette}>Display label</Label>
          <TextInput
            value={label}
            onChangeText={setLabel}
            placeholder={device.captured.name || device.addr}
            placeholderTextColor={palette.textFaint}
            maxLength={48}
            style={inputStyle(palette)}
          />
        </View>
      </View>
      <Button
        label="Link device"
        palette={palette}
        loading={saving}
        onPress={async () => {
          setSaving(true);
          await onLink(label.trim() || device.captured?.name || '');
          setSaving(false);
          void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success);
          onClose();
        }}
      />
      <Button label="Not now" variant="ghost" onPress={onClose} palette={palette} />
    </Sheet>
  );
}

export function ApprovalSheet({
  approval,
  palette,
  onRespond,
  outDir,
}: {
  approval: ApprovalView | null;
  palette: Palette;
  outDir: string;
  onRespond: (accept: boolean, remember: boolean) => void;
}) {
  if (!approval) return null;
  const visible = approval.files;
  return (
    <Sheet
      visible
      onClose={() => onRespond(false, false)}
      palette={palette}
      title="Incoming transfer"
      subtitle={`${approval.peer_name} · ${approval.files.length} files · ${fmtBytes(approval.total_bytes)}`}
    >
      <View style={{ gap: 10, paddingBottom: space.md }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
          <Avatar name={approval.peer_name} seed={approval.peer_id} size={40} palette={palette} />
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: type.h2, fontWeight: '600', color: palette.text }}>{approval.peer_name}</Text>
            <Text style={{ fontSize: type.small, color: palette.textMuted }}>
              id {shortId(approval.peer_id)} · {approval.peer_platform || 'unknown'}
            </Text>
          </View>
          <Pill label="Incoming" tone="warning" palette={palette} />
        </View>

        <View
          style={{
            backgroundColor: palette.surface,
            borderRadius: radius.md,
            borderWidth: 1,
            borderColor: palette.border,
            maxHeight: 200,
            overflow: 'hidden',
          }}
        >
          <ScrollView contentContainerStyle={{ padding: 12, gap: 6 }}>
            {visible.map((file) => (
              <View key={file.name} style={{ flexDirection: 'row', gap: 10, alignItems: 'center' }}>
                <Text numberOfLines={1} style={{ flex: 1, fontSize: type.small, color: palette.text }}>
                  {file.name}
                </Text>
                <Text style={{ fontSize: type.tiny, color: palette.textMuted }}>{fmtBytes(file.size)}</Text>
              </View>
            ))}
          </ScrollView>
        </View>

        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
          <Ionicons name="download-outline" size={15} color={palette.textMuted} />
          <Text numberOfLines={1} style={{ flex: 1, fontSize: type.small, color: palette.textMuted }}>
            Saving to {outDir || 'your QuicDrop folder'}
          </Text>
        </View>
      </View>

      <Button
        label="Always accept"
        icon="shield-checkmark-outline"
        onPress={() => onRespond(true, true)}
        palette={palette}
      />
      <View style={{ height: space.sm }} />
      <Button label="Accept once" variant="secondary" onPress={() => onRespond(true, false)} palette={palette} />
      <View style={{ height: space.sm }} />
      <Button label="Decline" variant="danger" onPress={() => onRespond(false, false)} palette={palette} />
    </Sheet>
  );
}

export function TransferSheet({
  palette,
  title,
  subtitle,
  children,
  visible,
  onClose,
}: {
  palette: Palette;
  title: string;
  subtitle?: string;
  children: React.ReactNode;
  visible: boolean;
  onClose: () => void;
}) {
  return (
    <Sheet visible={visible} onClose={onClose} palette={palette} title={title} subtitle={subtitle}>
      {children}
      <Button label="Close" variant="ghost" onPress={onClose} palette={palette} />
    </Sheet>
  );
}

export function SettingsSheet({
  visible,
  onClose,
  palette,
  status,
  config,
  trust,
  onSave,
  onClearHistory,
  onForget,
}: {
  visible: boolean;
  onClose: () => void;
  palette: Palette;
  status: Status | null;
  config: ConfigView | null;
  trust: TrustedPeer[];
  onSave: (patch: { name?: string; policy?: Policy; concurrency?: number }) => Promise<void>;
  onClearHistory: () => void;
  onForget: (deviceId: string) => void;
}) {
  const [name, setName] = useState(status?.name ?? '');
  const [policy, setPolicy] = useState<Policy>(config?.policy ?? 'ask');
  const [concurrency, setConcurrency] = useState(config?.concurrency ?? 8);
  const [saving, setSaving] = useState(false);
  const [note, setNote] = useState<string | null>(null);

  useEffect(() => {
    if (!visible) return;
    setName(status?.name ?? '');
    setPolicy(config?.policy ?? 'ask');
    setConcurrency(config?.concurrency ?? 8);
    setNote(null);
  }, [visible, status?.name, config?.policy, config?.concurrency]);

  const addresses = useMemo(() => status?.local_addrs ?? [], [status?.local_addrs]);

  const save = async () => {
    setSaving(true);
    await onSave({ name: name.trim() || undefined, policy, concurrency });
    setSaving(false);
    setNote('Saved');
    void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success);
  };

  return (
    <Sheet visible={visible} onClose={onClose} palette={palette} title="Settings">
      <View style={{ gap: space.xl, paddingBottom: space.lg }}>
        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Device</Text>
          <Label palette={palette}>Name</Label>
          <TextInput
            value={name}
            onChangeText={setName}
            placeholder="This device"
            placeholderTextColor={palette.textFaint}
            maxLength={48}
            style={inputStyle(palette)}
          />
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
            <Text style={{ fontSize: type.small, color: palette.textMuted }}>
              id {status?.short_id || shortId(status?.device_id ?? '')}
            </Text>
            <Pressable
              accessibilityRole="button"
              onPress={() => {
                void Clipboard.setStringAsync(status?.device_id ?? '');
                setNote('Device id copied');
              }}
              style={{ paddingHorizontal: 8, paddingVertical: 4 }}
            >
              <Text style={{ fontSize: type.small, color: palette.accent, fontWeight: '600' }}>Copy</Text>
            </Pressable>
          </View>
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Receiving</Text>
          <Label palette={palette}>Unknown devices</Label>
          <Choice
            options={[
              { value: 'ask', label: 'Ask' },
              { value: 'auto', label: 'Accept' },
              { value: 'deny', label: 'Reject' },
            ]}
            value={policy}
            onChange={(value) => setPolicy(value as Policy)}
            palette={palette}
          />
          <Text style={{ fontSize: type.small, color: palette.textFaint, lineHeight: 17 }}>
            {policy === 'ask'
              ? 'Approve every transfer from a device that is not trusted.'
              : policy === 'auto'
                ? 'Accept files from any device on the network.'
                : 'Refuse files from any device that is not trusted.'}
          </Text>
          <Text style={{ fontSize: type.small, color: palette.textMuted }}>
            Saving to {config?.out_dir ?? status?.out_dir ?? '—'}
          </Text>
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Network</Text>
          <Label palette={palette}>Parallel streams</Label>
          <Choice
            options={[2, 4, 8, 12, 16].map((value) => ({ value, label: String(value) }))}
            value={concurrency}
            onChange={setConcurrency}
            palette={palette}
          />
          <Text style={{ fontSize: type.small, color: palette.textMuted }}>
            QUIC udp/{status?.quic_port ?? '—'} · discovery udp/{status?.discovery_port ?? '—'}
          </Text>
          {addresses.length ? (
            <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6 }}>
              {addresses.map((ip) => (
                <Pressable
                  key={ip}
                  accessibilityRole="button"
                  onPress={() => {
                    void Clipboard.setStringAsync(`${ip}:${status?.quic_port ?? ''}`);
                    setNote(`Copied ${ip}`);
                  }}
                  style={{
                    paddingHorizontal: 9,
                    paddingVertical: 5,
                    borderRadius: 7,
                    backgroundColor: palette.surface,
                    borderWidth: 1,
                    borderColor: palette.border,
                  }}
                >
                  <Text style={{ fontSize: type.tiny, color: palette.textMuted }}>{ip}</Text>
                </Pressable>
              ))}
            </View>
          ) : null}
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Trusted devices</Text>
          {trust.length === 0 ? (
            <Text style={{ fontSize: type.small, color: palette.textMuted }}>None yet.</Text>
          ) : (
            <View style={{ backgroundColor: palette.surface, borderRadius: radius.md, borderWidth: 1, borderColor: palette.border }}>
              {trust.map((peer) => (
                <View
                  key={peer.device_id}
                  style={{
                    flexDirection: 'row',
                    alignItems: 'center',
                    gap: 10,
                    paddingHorizontal: 12,
                    paddingVertical: 10,
                  }}
                >
                  <Avatar name={peer.name} seed={peer.device_id} size={28} palette={palette} />
                  <View style={{ flex: 1 }}>
                    <Text numberOfLines={1} style={{ fontSize: type.body, color: palette.text }}>
                      {peer.name}
                    </Text>
                    <Text style={{ fontSize: type.tiny, color: palette.textMuted }}>
                      {timeAgo(peer.last_seen ?? 0)}
                    </Text>
                  </View>
                  <Pressable
                    accessibilityRole="button"
                    accessibilityLabel={`Forget ${peer.name}`}
                    hitSlop={10}
                    onPress={() => onForget(peer.device_id)}
                  >
                    <Ionicons name="trash-outline" size={16} color={palette.textFaint} />
                  </Pressable>
                </View>
              ))}
            </View>
          )}
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>History</Text>
          <Row icon="trash-outline" label="Clear finished transfers" palette={palette} tone="danger" onPress={onClearHistory} />
        </View>

        <View style={{ gap: 4 }}>
          <Text style={sectionTitle(palette)}>About</Text>
          <Row icon="information-circle-outline" label="Version" value={status?.version ?? '—'} palette={palette} />
          <Row icon="phone-portrait-outline" label="Platform" value={status?.platform ?? '—'} palette={palette} />
          <Row icon="folder-outline" label="Config" value={status?.config_dir ?? '—'} palette={palette} />
        </View>
      </View>

      {note ? <Text style={{ color: palette.success, fontSize: type.small, marginBottom: 8 }}>{note}</Text> : null}
      <Button label="Save changes" onPress={save} loading={saving} palette={palette} />
      <View style={{ height: space.sm }} />
      <Button label="Close" variant="ghost" onPress={onClose} palette={palette} />
    </Sheet>
  );
}

function sectionTitle(palette: Palette) {
  return {
    fontSize: type.tiny,
    fontWeight: '700' as const,
    letterSpacing: 0.6,
    textTransform: 'uppercase' as const,
    color: palette.textFaint,
  };
}

export const sheetStyles = StyleSheet.create({});
