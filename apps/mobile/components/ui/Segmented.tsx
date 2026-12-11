import { Pressable, Text, View } from 'react-native';

import { radius, type, type Palette } from '../../lib/theme';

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
