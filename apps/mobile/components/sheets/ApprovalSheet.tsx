import { Ionicons } from '@expo/vector-icons';
import { ScrollView, Text, View } from 'react-native';

import { deliversToDownloads } from '../../lib/downloads';
import { fmtBytes, shortId } from '../../lib/format';
import { radius, space, type, type Palette } from '../../lib/theme';
import type { ApprovalView } from '../../lib/types';
import { Avatar, Button, Pill, Sheet } from '../ui';

export function ApprovalSheet({
  approval,
  palette,
  onRespond,
  outDir,
}: {
  approval: ApprovalView | null;
  palette: Palette;
  outDir: string;
  onRespond: (accept: boolean, remember: boolean) => void;
}) {
  if (!approval) return null;
  const visible = approval.files;
  return (
    <Sheet
      visible
      onClose={() => onRespond(false, false)}
      palette={palette}
      title="Incoming transfer"
      subtitle={`${approval.peer_name} · ${approval.files.length} files · ${fmtBytes(approval.total_bytes)}`}
    >
      <View style={{ gap: 10, paddingBottom: space.md }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
          <Avatar name={approval.peer_name} seed={approval.peer_id} size={40} palette={palette} />
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: type.h2, fontWeight: '600', color: palette.text }}>{approval.peer_name}</Text>
            <Text style={{ fontSize: type.small, color: palette.textMuted }}>
              id {shortId(approval.peer_id)} · {approval.peer_platform || 'unknown'}
            </Text>
          </View>
          <Pill label="Incoming" tone="warning" palette={palette} />
        </View>

        <View
          style={{
            backgroundColor: palette.surface,
            borderRadius: radius.md,
            borderWidth: 1,
            borderColor: palette.border,
            maxHeight: 200,
            overflow: 'hidden',
          }}
        >
          <ScrollView contentContainerStyle={{ padding: 12, gap: 6 }}>
            {visible.map((file) => (
              <View key={file.name} style={{ flexDirection: 'row', gap: 10, alignItems: 'center' }}>
                <Text numberOfLines={1} style={{ flex: 1, fontSize: type.small, color: palette.text }}>
                  {file.name}
                </Text>
                <Text style={{ fontSize: type.tiny, color: palette.textMuted }}>{fmtBytes(file.size)}</Text>
              </View>
            ))}
          </ScrollView>
        </View>

        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
          <Ionicons name="download-outline" size={15} color={palette.textMuted} />
          <Text numberOfLines={1} style={{ flex: 1, fontSize: type.small, color: palette.textMuted }}>
            {deliversToDownloads()
              ? 'Arrives in Download/QuicDrop'
              : `Saving to ${outDir || 'your QuicDrop folder'}`}
          </Text>
        </View>
      </View>

      <Button
        label="Always accept"
        icon="shield-checkmark-outline"
        onPress={() => onRespond(true, true)}
        palette={palette}
      />
      <View style={{ height: space.sm }} />
      <Button label="Accept once" variant="secondary" onPress={() => onRespond(true, false)} palette={palette} />
      <View style={{ height: space.sm }} />
      <Button label="Decline" variant="danger" onPress={() => onRespond(false, false)} palette={palette} />
    </Sheet>
  );
}
