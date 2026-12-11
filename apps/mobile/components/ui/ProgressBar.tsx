import { View } from 'react-native';

import { type Palette } from '../../lib/theme';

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
