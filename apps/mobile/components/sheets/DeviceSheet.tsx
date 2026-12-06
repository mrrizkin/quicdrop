import { Text, View } from 'react-native';

import { shortId } from '../../lib/format';
import type { DeviceRow } from '../../lib/state';
import { radius, space, type, type Palette } from '../../lib/theme';
import { Avatar, Button, Pill, Sheet } from '../ui';
import { Row } from './shared';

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
