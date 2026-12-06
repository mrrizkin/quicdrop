import { Ionicons } from '@expo/vector-icons';
import * as Haptics from 'expo-haptics';
import { Pressable, Text, View } from 'react-native';

import { radius, type, type Palette } from '../../lib/theme';

export function inputStyle(palette: Palette) {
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

export function Label({ children, palette }: { children: string; palette: Palette }) {
  return (
    <Text style={{ fontSize: type.small, color: palette.textMuted, marginBottom: 6, fontWeight: '500' }}>
      {children}
    </Text>
  );
}

export function Choice<T extends string | number>({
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

export function Row({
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

export function sectionTitle(palette: Palette) {
  return {
    fontSize: type.tiny,
    fontWeight: '700' as const,
    letterSpacing: 0.6,
    textTransform: 'uppercase' as const,
    color: palette.textFaint,
  };
}
