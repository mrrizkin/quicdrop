/** Floating action button that opens the add-device sheet. */

import { Ionicons } from '@expo/vector-icons';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { type, type Palette } from '../lib/theme';

export function AddDeviceFab({
  palette,
  insetsBottom,
  onPress,
}: {
  palette: Palette;
  insetsBottom: number;
  onPress: () => void;
}) {
  return (
    <View
      pointerEvents="box-none"
      style={{ position: 'absolute', left: 0, right: 0, bottom: insetsBottom + 18, alignItems: 'center' }}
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
          onPress={onPress}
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
  );
}
