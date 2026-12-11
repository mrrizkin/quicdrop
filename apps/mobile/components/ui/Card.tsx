import { ReactNode } from 'react';
import { StyleSheet, View, type StyleProp, type ViewStyle } from 'react-native';

import { radius, space, type Palette } from '../../lib/theme';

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
