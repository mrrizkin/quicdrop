/** Transfer cards with a single glance hierarchy: state, progress, then detail. */

import { Ionicons } from '@expo/vector-icons';
import { Pressable, Text, View } from 'react-native';

import {
  filePhase,
  fmtBytes,
  fmtEta,
  fmtRate,
  phaseLabel,
  progressRatio,
  timeAgo,
  transferPhase,
  transferTitle,
} from '../lib/format';
import type { TransferView } from '../lib/types';
import { radius, space, type, type Palette } from '../lib/theme';
import { EmptyState, Pill, ProgressBar } from './ui';
import { Avatar } from './ui';

function tone(phase: ReturnType<typeof transferPhase>): 'accent' | 'success' | 'warning' | 'danger' | 'neutral' {
  switch (phase) {
    case 'active':
    case 'verifying':
    case 'waiting':
      return 'accent';
    case 'done':
      return 'success';
    case 'failed':
      return 'danger';
    case 'declined':
    case 'cancelled':
      return 'warning';
  }
}

export function TransferList({
  transfers,
  palette,
  onCancel,
  onOpen,
}: {
  transfers: TransferView[];
  palette: Palette;
  onCancel: (id: string) => void;
  onOpen: (transfer: TransferView) => void;
}) {
  if (!transfers.length) {
    return (
      <EmptyState
        icon="swap-vertical-outline"
        title="No transfers yet"
        hint="Pick a device and send files. Anything you receive lands in this list."
        palette={palette}
      />
    );
  }

  return (
    <View style={{ gap: 10 }}>
      {transfers.map((transfer) => {
        const phase = transferPhase(transfer);
        const running = phase === 'active' || phase === 'verifying' || phase === 'waiting';
        const ratio = progressRatio(transfer);
        const incoming = transfer.direction === 'in';
        const rate = transfer.avg_bps ? fmtRate(transfer.avg_bps) : null;
        const eta =
          running && transfer.total_bytes > transfer.transferred && (transfer.avg_bps ?? 0) > 0
            ? fmtEta((transfer.total_bytes - transfer.transferred) / (transfer.avg_bps ?? 1))
            : null;

        return (
          <Pressable
            key={transfer.id}
            accessibilityRole="button"
            accessibilityLabel={`${transfer.peer_name}, ${phaseLabel(phase)}`}
            onPress={() => onOpen(transfer)}
            style={({ pressed }) => ({
              backgroundColor: palette.surface,
              borderRadius: radius.lg,
              borderWidth: 1,
              borderColor: palette.border,
              padding: space.lg,
              gap: 10,
              opacity: pressed ? 0.92 : 1,
            })}
          >
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
              <Avatar name={transfer.peer_name} seed={transfer.peer_id} size={38} palette={palette} />
              <View style={{ flex: 1, minWidth: 0, gap: 3 }}>
                <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
                  <Text numberOfLines={1} style={{ fontSize: type.h2, fontWeight: '600', color: palette.text, flexShrink: 1 }}>
                    {transfer.peer_name || transfer.peer_id.slice(0, 8)}
                  </Text>
                  <Ionicons
                    name={incoming ? 'arrow-down-circle' : 'arrow-up-circle'}
                    size={14}
                    color={incoming ? palette.success : palette.accent}
                  />
                </View>
                <Text numberOfLines={1} style={{ fontSize: type.small, color: palette.textMuted }}>
                  {transferTitle(transfer)} · {fmtBytes(transfer.total_bytes)}
                </Text>
              </View>
              <Pill label={phaseLabel(phase)} tone={tone(phase)} palette={palette} />
            </View>

            {running || phase === 'failed' ? (
              <ProgressBar ratio={ratio} palette={palette} tone={phase === 'failed' ? 'danger' : 'accent'} />
            ) : null}

            <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
              <Text style={{ fontSize: type.small, color: palette.textMuted }}>
                {phase === 'done'
                  ? `Finished ${transfer.finished_at ? timeAgo(transfer.finished_at) : ''}`.trim()
                  : running
                    ? `${fmtBytes(transfer.transferred)} of ${fmtBytes(transfer.total_bytes)}`
                    : phaseLabel(phase)}
              </Text>
              {rate && running ? (
                <Text style={{ fontSize: type.small, color: palette.textFaint }}>· {rate}</Text>
              ) : null}
              {eta ? <Text style={{ fontSize: type.small, color: palette.textFaint }}>· {eta}</Text> : null}
              <View style={{ flex: 1 }} />
              {running ? (
                <Pressable
                  accessibilityRole="button"
                  accessibilityLabel="Cancel transfer"
                  hitSlop={10}
                  onPress={() => onCancel(transfer.id)}
                  style={({ pressed }) => ({
                    flexDirection: 'row',
                    alignItems: 'center',
                    gap: 5,
                    paddingHorizontal: 10,
                    paddingVertical: 6,
                    borderRadius: radius.sm,
                    backgroundColor: pressed ? palette.dangerSoft : 'transparent',
                  })}
                >
                  <Ionicons name="close-circle-outline" size={15} color={palette.danger} />
                  <Text style={{ fontSize: type.small, color: palette.danger, fontWeight: '600' }}>Cancel</Text>
                </Pressable>
              ) : null}
            </View>

            {transfer.error ? (
              <View style={{ flexDirection: 'row', gap: 6, alignItems: 'flex-start' }}>
                <Ionicons name="alert-circle" size={14} color={palette.danger} />
                <Text style={{ flex: 1, fontSize: type.small, color: palette.danger }}>{transfer.error}</Text>
              </View>
            ) : null}

            {transfer.files.length > 1 ? (
              <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 2 }}>
                {transfer.files.slice(0, 4).map((file) => {
                  const state = filePhase(file);
                  return (
                    <View
                      key={file.name}
                      style={{
                        flexDirection: 'row',
                        alignItems: 'center',
                        gap: 4,
                        paddingHorizontal: 7,
                        paddingVertical: 3,
                        borderRadius: 6,
                        backgroundColor: palette.surfaceAlt,
                        maxWidth: '70%',
                      }}
                    >
                      <Ionicons
                        name={
                          state === 'done'
                            ? 'checkmark-circle'
                            : state === 'failed'
                              ? 'alert-circle'
                              : 'ellipse-outline'
                        }
                        size={11}
                        color={
                          state === 'done' ? palette.success : state === 'failed' ? palette.danger : palette.textFaint
                        }
                      />
                      <Text numberOfLines={1} style={{ fontSize: type.tiny, color: palette.textMuted }}>
                        {file.name.split('/').pop()}
                      </Text>
                    </View>
                  );
                })}
                {transfer.files.length > 4 ? (
                  <Text style={{ fontSize: type.tiny, color: palette.textFaint, alignSelf: 'center' }}>
                    +{transfer.files.length - 4}
                  </Text>
                ) : null}
              </View>
            ) : null}
          </Pressable>
        );
      })}
    </View>
  );
}

export { space, type };
