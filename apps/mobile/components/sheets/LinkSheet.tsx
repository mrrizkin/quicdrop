import * as Haptics from 'expo-haptics';
import { useEffect, useState } from 'react';
import { TextInput, View } from 'react-native';

import { shortId } from '../../lib/format';
import type { DeviceRow } from '../../lib/state';
import { space, type, type Palette } from '../../lib/theme';
import { Button, Sheet } from '../ui';
import { Label, Row, inputStyle } from './shared';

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
      title="Link identity"
    >
      <View style={{ gap: space.md, paddingBottom: space.lg }}>
        <Row icon="finger-print-outline" label="Fingerprint" value={shortId(device.captured.deviceId)} palette={palette} />
        <Row icon="hardware-chip-outline" label="Platform" value={device.captured.platform || 'unknown'} palette={palette} />
        <View>
          <Label palette={palette}>Label</Label>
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
