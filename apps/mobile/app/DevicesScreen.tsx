/** The devices tab: nearby peers, saved addresses, and trusted devices. */

import { Text } from 'react-native';

import { DeviceList, TrustedList } from '../components/DeviceList';
import type { DeviceRow } from '../lib/state';
import type { TrustedPeer } from '../lib/types';
import { type, type Palette } from '../lib/theme';

export function DevicesScreen({
  palette,
  devices,
  trust,
  demo,
  onAdd,
  onSelect,
  onForget,
}: {
  palette: Palette;
  devices: DeviceRow[];
  trust: TrustedPeer[];
  demo: boolean;
  onAdd: () => void;
  onSelect: (device: DeviceRow) => void;
  onForget: (deviceId: string) => void;
}) {
  return (
    <>
      <DeviceList devices={devices} palette={palette} onAdd={onAdd} onSelect={onSelect} />
      <TrustedList palette={palette} peers={trust} onForget={onForget} />
      {demo ? (
        <Text style={{ fontSize: type.tiny, color: palette.textFaint, textAlign: 'center' }}>
          Demo engine: this build has no native module, so transfers are simulated.
        </Text>
      ) : null}
    </>
  );
}
