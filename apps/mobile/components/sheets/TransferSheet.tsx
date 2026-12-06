import { type Palette } from '../../lib/theme';
import { Button, Sheet } from '../ui';

export function TransferSheet({
  palette,
  title,
  subtitle,
  children,
  visible,
  onClose,
}: {
  palette: Palette;
  title: string;
  subtitle?: string;
  children: React.ReactNode;
  visible: boolean;
  onClose: () => void;
}) {
  return (
    <Sheet visible={visible} onClose={onClose} palette={palette} title={title} subtitle={subtitle}>
      {children}
      <Button label="Close" variant="ghost" onPress={onClose} palette={palette} />
    </Sheet>
  );
}
