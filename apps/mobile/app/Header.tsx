/** Top chrome: this device, the screen switcher, and the error banner. */

import { Ionicons } from '@expo/vector-icons';
import { Pressable, Text, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Avatar, IconButton, Segmented } from '../components/ui';
import type { QuicdropValue } from '../lib/state';
import { radius, space, type, type Palette } from '../lib/theme';

export function Header({
  palette,
  q,
  onOpenSettings,
}: {
  palette: Palette;
  q: QuicdropValue;
  onOpenSettings: () => void;
}) {
  const insets = useSafeAreaInsets();
  return (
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
          onPress={onOpenSettings}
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
  );
}
