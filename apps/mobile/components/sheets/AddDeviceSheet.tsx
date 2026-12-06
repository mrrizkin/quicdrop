import * as Haptics from 'expo-haptics';
import { useEffect, useState } from 'react';
import { Text, TextInput, View } from 'react-native';

import { space, type, type Palette } from '../../lib/theme';
import { Button, Sheet } from '../ui';
import { Label, inputStyle } from './shared';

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
