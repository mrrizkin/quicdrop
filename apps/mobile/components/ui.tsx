/** Shared presentation primitives: cards, pills, buttons, sheets, progress. */

import { Ionicons } from '@expo/vector-icons';
import { ReactNode } from 'react';
import {
  Modal,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  View,
  type StyleProp,
  type ViewStyle,
} from 'react-native';

import { avatarColor, avatarInk, radius, space, type, type Palette } from '../lib/theme';
import { initial } from '../lib/format';

type IoniconName = keyof typeof Ionicons.glyphMap;

export function Avatar({
  name,
  seed,
  size = 44,
  palette,
}: {
  name: string;
  seed: string;
  size?: number;
  palette: Palette;
}) {
  return (
    <View
      style={{
        width: size,
        height: size,
        borderRadius: size / 2,
        backgroundColor: avatarColor(seed, palette),
        alignItems: 'center',
        justifyContent: 'center',
      }}
    >
      <Text
        style={{
          color: avatarInk(seed, palette),
          fontSize: size * 0.4,
          fontWeight: '700',
        }}
      >
        {initial(name)}
      </Text>
    </View>
  );
}

export function Card({
  children,
  palette,
  style,
}: {
  children: ReactNode;
  palette: Palette;
  style?: StyleProp<ViewStyle>;
}) {
  return (
    <View
      style={[
        {
          backgroundColor: palette.surface,
          borderRadius: radius.lg,
          borderWidth: StyleSheet.hairlineWidth,
          borderColor: palette.border,
          padding: space.lg,
        },
        style,
      ]}
    >
      {children}
    </View>
  );
}

export function Pill({
  label,
  tone,
  palette,
}: {
  label: string;
  tone: 'accent' | 'success' | 'warning' | 'danger' | 'neutral';
  palette: Palette;
}) {
  const map = {
    accent: { fg: palette.accent, bg: palette.accentSoft },
    success: { fg: palette.success, bg: palette.successSoft },
    warning: { fg: palette.warning, bg: palette.warningSoft },
    danger: { fg: palette.danger, bg: palette.dangerSoft },
    neutral: { fg: palette.textMuted, bg: palette.surfaceAlt },
  } as const;
  const { fg, bg } = map[tone];
  return (
    <View style={{ backgroundColor: bg, paddingHorizontal: 8, paddingVertical: 3, borderRadius: 7 }}>
      <Text style={{ color: fg, fontSize: type.tiny, fontWeight: '700' }}>{label}</Text>
    </View>
  );
}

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

export function ProgressBar({
  ratio,
  palette,
  tone = 'accent',
  height = 6,
}: {
  ratio: number;
  palette: Palette;
  tone?: 'accent' | 'success' | 'danger';
  height?: number;
}) {
  const color = tone === 'success' ? palette.success : tone === 'danger' ? palette.danger : palette.accent;
  return (
    <View
      style={{
        height,
        borderRadius: height,
        backgroundColor: palette.surfaceAlt,
        overflow: 'hidden',
      }}
    >
      <View
        style={{
          width: `${Math.min(100, Math.max(0, ratio * 100))}%`,
          height: '100%',
          borderRadius: height,
          backgroundColor: color,
        }}
      />
    </View>
  );
}

export function Segmented({
  options,
  value,
  onChange,
  palette,
}: {
  options: { value: string; label: string; badge?: number }[];
  value: string;
  onChange: (value: string) => void;
  palette: Palette;
}) {
  return (
    <View
      style={{
        flexDirection: 'row',
        backgroundColor: palette.surfaceAlt,
        borderRadius: radius.md,
        padding: 3,
        gap: 3,
      }}
    >
      {options.map((option) => {
        const active = option.value === value;
        return (
          <Pressable
            key={option.value}
            accessibilityRole="tab"
            accessibilityState={{ selected: active }}
            onPress={() => onChange(option.value)}
            style={{
              flex: 1,
              flexDirection: 'row',
              alignItems: 'center',
              justifyContent: 'center',
              gap: 6,
              paddingVertical: 8,
              borderRadius: radius.sm + 2,
              backgroundColor: active ? palette.surface : 'transparent',
            }}
          >
            <Text
              style={{
                color: active ? palette.text : palette.textMuted,
                fontSize: type.body,
                fontWeight: active ? '600' : '500',
              }}
            >
              {option.label}
            </Text>
            {option.badge ? (
              <View
                style={{
                  minWidth: 18,
                  paddingHorizontal: 5,
                  paddingVertical: 1,
                  borderRadius: 9,
                  backgroundColor: active ? palette.accentSoft : palette.border,
                }}
              >
                <Text
                  style={{
                    fontSize: type.tiny,
                    fontWeight: '700',
                    color: active ? palette.accent : palette.textMuted,
                    textAlign: 'center',
                  }}
                >
                  {option.badge}
                </Text>
              </View>
            ) : null}
          </Pressable>
        );
      })}
    </View>
  );
}

export function Sheet({
  visible,
  onClose,
  children,
  palette,
  title,
  subtitle,
  scroll = true,
}: {
  visible: boolean;
  onClose: () => void;
  children: ReactNode;
  palette: Palette;
  title?: string;
  subtitle?: string;
  scroll?: boolean;
}) {
  return (
    <Modal
      visible={visible}
      transparent
      animationType="slide"
      onRequestClose={onClose}
      statusBarTranslucent
    >
      <View style={{ flex: 1, backgroundColor: palette.scrim, justifyContent: 'flex-end' }}>
        <Pressable style={{ flex: 1 }} onPress={onClose} accessibilityLabel="Close" />
        <View
          style={{
            backgroundColor: palette.bg,
            borderTopLeftRadius: radius.xl,
            borderTopRightRadius: radius.xl,
            paddingTop: space.md,
            paddingBottom: space.xxl,
            maxHeight: '86%',
          }}
        >
          <View
            style={{
              alignSelf: 'center',
              width: 42,
              height: 4,
              borderRadius: 2,
              backgroundColor: palette.border,
              marginBottom: space.md,
            }}
          />
          {title ? (
            <View style={{ paddingHorizontal: space.xl, paddingBottom: space.sm }}>
              <Text style={{ fontSize: type.h1, fontWeight: '700', color: palette.text }}>{title}</Text>
              {subtitle ? (
                <Text style={{ fontSize: type.small, color: palette.textMuted, marginTop: 4 }}>
                  {subtitle}
                </Text>
              ) : null}
            </View>
          ) : null}
          {scroll ? (
            <ScrollView
              contentContainerStyle={{ paddingHorizontal: space.xl, paddingVertical: space.sm }}
              keyboardShouldPersistTaps="handled"
              showsVerticalScrollIndicator={false}
            >
              {children}
            </ScrollView>
          ) : (
            <View style={{ paddingHorizontal: space.xl }}>{children}</View>
          )}
        </View>
      </View>
    </Modal>
  );
}

export function EmptyState({
  icon,
  title,
  hint,
  palette,
}: {
  icon: IoniconName;
  title: string;
  hint: string;
  palette: Palette;
}) {
  return (
    <View style={{ alignItems: 'center', paddingVertical: 56, paddingHorizontal: space.xl, gap: 8 }}>
      <View
        style={{
          width: 62,
          height: 62,
          borderRadius: 31,
          backgroundColor: palette.surfaceAlt,
          alignItems: 'center',
          justifyContent: 'center',
          marginBottom: 4,
        }}
      >
        <Ionicons name={icon} size={26} color={palette.textFaint} />
      </View>
      <Text style={{ fontSize: type.h2, fontWeight: '600', color: palette.text }}>{title}</Text>
      <Text style={{ fontSize: type.small, color: palette.textMuted, textAlign: 'center', lineHeight: 18 }}>
        {hint}
      </Text>
    </View>
  );
}
