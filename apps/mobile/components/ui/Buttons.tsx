import { Ionicons } from '@expo/vector-icons';
import { Pressable, Text, type StyleProp, type ViewStyle } from 'react-native';

import { radius, type, type Palette } from '../../lib/theme';
import type { IoniconName } from './types';

export function Button({
  label,
  icon,
  onPress,
  palette,
  variant = 'primary',
  disabled,
  loading,
  compact,
  style,
}: {
  label: string;
  icon?: IoniconName;
  onPress: () => void;
  palette: Palette;
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
  disabled?: boolean;
  loading?: boolean;
  compact?: boolean;
  style?: StyleProp<ViewStyle>;
}) {
  const skin = {
    primary: { bg: palette.accent, fg: palette.accentInk, border: palette.accent },
    secondary: { bg: palette.surface, fg: palette.text, border: palette.border },
    ghost: { bg: 'transparent', fg: palette.textMuted, border: 'transparent' },
    danger: { bg: palette.dangerSoft, fg: palette.danger, border: palette.dangerSoft },
  }[variant];
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      disabled={disabled || loading}
      onPress={onPress}
      style={({ pressed }) => [
        {
          flexDirection: 'row',
          alignItems: 'center',
          justifyContent: 'center',
          gap: 8,
          backgroundColor: skin.bg,
          borderColor: skin.border,
          borderWidth: variant === 'ghost' ? 0 : 1,
          borderRadius: radius.md,
          paddingVertical: compact ? 9 : 14,
          paddingHorizontal: compact ? 12 : 18,
          minHeight: compact ? 38 : 50,
          opacity: disabled ? 0.45 : pressed ? 0.82 : 1,
        },
        style,
      ]}
    >
      {icon ? <Ionicons name={icon} size={compact ? 16 : 18} color={skin.fg} /> : null}
      <Text style={{ color: skin.fg, fontSize: compact ? type.small : type.body, fontWeight: '600' }}>
        {loading ? 'Working…' : label}
      </Text>
    </Pressable>
  );
}

export function IconButton({
  icon,
  onPress,
  palette,
  size = 40,
  tint,
  accessibilityLabel,
}: {
  icon: IoniconName;
  onPress: () => void;
  palette: Palette;
  size?: number;
  tint?: string;
  accessibilityLabel: string;
}) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={accessibilityLabel}
      hitSlop={8}
      onPress={onPress}
      style={({ pressed }) => ({
        width: size,
        height: size,
        borderRadius: size / 2,
        alignItems: 'center',
        justifyContent: 'center',
        backgroundColor: pressed ? palette.surfaceAlt : 'transparent',
      })}
    >
      <Ionicons name={icon} size={size * 0.52} color={tint ?? palette.textMuted} />
    </Pressable>
  );
}
