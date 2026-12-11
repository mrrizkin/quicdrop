import { Ionicons } from '@expo/vector-icons';
import { Text, View } from 'react-native';

import { space, type, type Palette } from '../../lib/theme';
import type { IoniconName } from './types';

export function EmptyState({
  icon,
  title,
  hint,
  palette,
}: {
  icon: IoniconName;
  title: string;
  hint?: string;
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
      {hint ? (
        <Text style={{ fontSize: type.small, color: palette.textMuted, textAlign: 'center', lineHeight: 18 }}>
          {hint}
        </Text>
      ) : null}
    </View>
  );
}
