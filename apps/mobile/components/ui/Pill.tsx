import { Text, View } from 'react-native';

import { type, type Palette } from '../../lib/theme';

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
