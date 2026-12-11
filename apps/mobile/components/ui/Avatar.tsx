import { Text, View } from 'react-native';

import { initial } from '../../lib/format';
import { avatarColor, avatarInk, type Palette } from '../../lib/theme';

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
