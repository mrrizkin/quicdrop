/** The transfers tab. */

import { TransferList } from '../components/TransferList';
import type { Palette } from '../lib/theme';
import type { TransferView } from '../lib/types';

export function TransfersScreen({
  palette,
  transfers,
  onCancel,
  onOpen,
}: {
  palette: Palette;
  transfers: TransferView[];
  onCancel: (id: string) => void;
  onOpen: (transfer: TransferView) => void;
}) {
  return (
    <TransferList
      transfers={transfers}
      palette={palette}
      onCancel={onCancel}
      onOpen={onOpen}
    />
  );
}
