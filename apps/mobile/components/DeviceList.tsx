/** Device routes: nearby peers and saved addresses, grouped and touch friendly. */

import { Ionicons } from '@expo/vector-icons';
import { Pressable, Text, View } from 'react-native';

import { timeAgo } from '../lib/format';
import type { DeviceRow } from '../lib/state';
import { radius, space, type, type Palette } from '../lib/theme';
import { Avatar, EmptyState } from './ui';

function platformIcon(platform: string): keyof typeof Ionicons.glyphMap {
  const value = platform.toLowerCase();
  if (value.includes('android') || value.includes('ios')) return 'phone-portrait-outline';
  if (value.includes('mac') || value.includes('linux') || value.includes('windows')) return 'laptop-outline';
  return 'hardware-chip-outline';
}

export function DeviceList({
  devices,
  palette,
  onSelect,
  onAdd,
}: {
  devices: DeviceRow[];
  palette: Palette;
  onSelect: (device: DeviceRow) => void;
  onAdd: () => void;
}) {
  const nearby = devices.filter((device) => !device.saved);
  const saved = devices.filter((device) => device.saved);

  if (!devices.length) {
    return (
      <View>
        <EmptyState
          icon="radio-outline"
          title="No devices yet"
          hint="Devices on this network show up here. Add one by address when discovery cannot reach it."
          palette={palette}
        />
        <Pressable
          accessibilityRole="button"
          onPress={onAdd}
          style={({ pressed }) => ({
            flexDirection: 'row',
            alignItems: 'center',
            justifyContent: 'center',
            gap: 8,
            marginHorizontal: space.lg,
            paddingVertical: 14,
            borderRadius: radius.md,
            borderWidth: 1,
            borderColor: palette.border,
            borderStyle: 'dashed',
            opacity: pressed ? 0.7 : 1,
          })}
        >
          <Ionicons name="add" size={18} color={palette.accent} />
          <Text style={{ color: palette.accent, fontSize: type.body, fontWeight: '600' }}>
            Add a device by address
          </Text>
        </Pressable>
      </View>
    );
  }

  return (
    <View style={{ gap: space.md }}>
      {nearby.length ? (
        <Section title="Nearby" palette={palette}>
          {nearby.map((device) => (
            <DeviceCard key={device.key} device={device} palette={palette} onPress={() => onSelect(device)} />
          ))}
        </Section>
      ) : null}
      {saved.length ? (
        <Section title="Saved addresses" palette={palette}>
          {saved.map((device) => (
            <DeviceCard key={device.key} device={device} palette={palette} onPress={() => onSelect(device)} />
          ))}
        </Section>
      ) : (
        <Pressable
          accessibilityRole="button"
          onPress={onAdd}
          style={({ pressed }) => ({
            flexDirection: 'row',
            alignItems: 'center',
            gap: 8,
            paddingVertical: 14,
            paddingHorizontal: space.lg,
            borderRadius: radius.md,
            backgroundColor: palette.surfaceAlt,
            opacity: pressed ? 0.7 : 1,
          })}
        >
          <Ionicons name="add" size={18} color={palette.accent} />
          <Text style={{ color: palette.text, fontSize: type.body, fontWeight: '500' }}>
            Reach a device by hostname or IP
          </Text>
        </Pressable>
      )}
    </View>
  );
}

function Section({
  title,
  palette,
  children,
}: {
  title: string;
  palette: Palette;
  children: React.ReactNode;
}) {
  return (
    <View style={{ gap: 6 }}>
      <Text
        style={{
          fontSize: type.tiny,
          fontWeight: '700',
          letterSpacing: 0.6,
          textTransform: 'uppercase',
          color: palette.textFaint,
          paddingHorizontal: 4,
        }}
      >
        {title}
      </Text>
      <View
        style={{
          backgroundColor: palette.surface,
          borderRadius: radius.lg,
          borderWidth: 1,
          borderColor: palette.border,
          overflow: 'hidden',
        }}
      >
        {children}
      </View>
    </View>
  );
}

function DeviceCard({
  device,
  palette,
  onPress,
}: {
  device: DeviceRow;
  palette: Palette;
  onPress: () => void;
}) {
  const detail = device.saved
    ? device.deviceId
      ? `${device.addr} · id ${device.deviceId.slice(0, 8)}`
      : `${device.addr} · not linked`
    : device.platform
      ? `${device.platform} · via ${device.addr}`
      : `via ${device.addr}`;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`Send to ${device.name}`}
      onPress={onPress}
      style={({ pressed }) => ({
        flexDirection: 'row',
        alignItems: 'center',
        gap: 12,
        paddingHorizontal: space.lg,
        paddingVertical: 12,
        minHeight: 68,
        backgroundColor: pressed ? palette.surfaceAlt : 'transparent',
      })}
    >
      <Avatar name={device.name} seed={device.deviceId || device.addr} size={44} palette={palette} />
      <View style={{ flex: 1, gap: 2 }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          <Text numberOfLines={1} style={{ fontSize: type.h2, fontWeight: '600', color: palette.text, flexShrink: 1 }}>
            {device.name}
          </Text>
          {device.trusted ? <Ionicons name="shield-checkmark" size={13} color={palette.success} /> : null}
          {device.saved && device.state === 'lost' ? (
            <Ionicons name="cloud-offline-outline" size={13} color={palette.warning} />
          ) : null}
        </View>
        <Text numberOfLines={1} style={{ fontSize: type.small, color: palette.textMuted }}>
          {detail}
        </Text>
      </View>
      <Ionicons name={platformIcon(device.platform)} size={17} color={palette.textFaint} />
      <Ionicons name="chevron-forward" size={17} color={palette.textFaint} />
    </Pressable>
  );
}

export function TrustedList({ palette, peers, onForget }: {
  palette: Palette;
  peers: { device_id: string; name: string; last_seen?: number }[];
  onForget: (deviceId: string) => void;
}) {
  if (!peers.length) return null;
  return (
    <View style={{ gap: 6 }}>
      <Text
        style={{
          fontSize: type.tiny,
          fontWeight: '700',
          letterSpacing: 0.6,
          textTransform: 'uppercase',
          color: palette.textFaint,
          paddingHorizontal: 4,
        }}
      >
        Trusted
      </Text>
      <View style={{ backgroundColor: palette.surface, borderRadius: radius.lg, borderWidth: 1, borderColor: palette.border }}>
        {peers.map((peer) => (
          <View
            key={peer.device_id}
            style={{
              flexDirection: 'row',
              alignItems: 'center',
              gap: 10,
              paddingHorizontal: space.lg,
              paddingVertical: 10,
            }}
          >
            <Avatar name={peer.name} seed={peer.device_id} size={30} palette={palette} />
            <View style={{ flex: 1 }}>
              <Text numberOfLines={1} style={{ fontSize: type.body, color: palette.text, fontWeight: '500' }}>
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
    </View>
  );
}
