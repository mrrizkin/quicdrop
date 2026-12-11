import { Ionicons } from '@expo/vector-icons';
import * as Clipboard from 'expo-clipboard';
import * as Haptics from 'expo-haptics';
import { useEffect, useMemo, useState } from 'react';
import { Platform, Pressable, Text, TextInput, View } from 'react-native';

import {
  chooseSaveFolder,
  hasAllFilesAccess,
  loadSaveTarget,
  requestAllFilesAccess,
  setSaveTarget,
  supportsDirectPath,
  supportsFolderPicker,
  useDirectPath,
  type SaveTarget,
} from '../../lib/downloads';
import { downloadDirectory } from '../../lib/backend';
import { shortId, timeAgo } from '../../lib/format';
import { radius, space, type, type Palette } from '../../lib/theme';
import type { ConfigView, Policy, Status, TrustedPeer } from '../../lib/types';
import { Avatar, Button, Sheet } from '../ui';
import { Choice, Label, Row, inputStyle, sectionTitle } from './shared';

export function SettingsSheet({
  visible,
  onClose,
  palette,
  status,
  config,
  trust,
  onSave,
  onOutDir,
  onClearHistory,
  onForget,
}: {
  visible: boolean;
  onClose: () => void;
  palette: Palette;
  status: Status | null;
  config: ConfigView | null;
  trust: TrustedPeer[];
  onSave: (patch: { name?: string; policy?: Policy; concurrency?: number }) => Promise<void>;
  onOutDir: (dir: string) => Promise<void>;
  onClearHistory: () => void;
  onForget: (deviceId: string) => void;
}) {
  const [name, setName] = useState(status?.name ?? '');
  const [policy, setPolicy] = useState<Policy>(config?.policy ?? 'ask');
  const [concurrency, setConcurrency] = useState(config?.concurrency ?? 8);
  const [saving, setSaving] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const [target, setTarget] = useState<SaveTarget>({ kind: 'downloads' });
  const [allFiles, setAllFiles] = useState(false);
  const [path, setPath] = useState('');

  useEffect(() => {
    if (!visible) return;
    setName(status?.name ?? '');
    setPolicy(config?.policy ?? 'ask');
    setConcurrency(config?.concurrency ?? 8);
    setNote(null);
    void loadSaveTarget().then((current) => {
      setTarget(current);
      setPath(current.kind === 'direct' ? current.path : '');
    });
    void hasAllFilesAccess().then(setAllFiles);
  }, [visible, status?.name, config?.policy, config?.concurrency]);

  const defaultFolder = Platform.OS === 'ios' ? 'QuicDrop (Files app)' : 'Download/QuicDrop';
  const sandbox = downloadDirectory();

  /** Switching away from a typed path puts the engine back into the sandbox. */
  const useSandbox = async () => {
    await onOutDir(sandbox);
    await setSaveTarget(null);
    setTarget({ kind: 'downloads' });
    setNote(`Saving to ${defaultFolder}`);
  };

  const addresses = useMemo(() => status?.local_addrs ?? [], [status?.local_addrs]);

  const save = async () => {
    setSaving(true);
    await onSave({ name: name.trim() || undefined, policy, concurrency });
    setSaving(false);
    setNote('Saved');
    void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success);
  };

  return (
    <Sheet visible={visible} onClose={onClose} palette={palette} title="Settings">
      <View style={{ gap: space.xl, paddingBottom: space.lg }}>
        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Device</Text>
          <Label palette={palette}>Name</Label>
          <TextInput
            value={name}
            onChangeText={setName}
            placeholder="This device"
            placeholderTextColor={palette.textFaint}
            maxLength={48}
            style={inputStyle(palette)}
          />
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
            <Text style={{ fontSize: type.small, color: palette.textMuted }}>
              id {status?.short_id || shortId(status?.device_id ?? '')}
            </Text>
            <Pressable
              accessibilityRole="button"
              onPress={() => {
                void Clipboard.setStringAsync(status?.device_id ?? '');
                setNote('Device id copied');
              }}
              style={{ paddingHorizontal: 8, paddingVertical: 4 }}
            >
              <Text style={{ fontSize: type.small, color: palette.accent, fontWeight: '600' }}>Copy</Text>
            </Pressable>
          </View>
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Receiving</Text>
          <Label palette={palette}>Unknown devices</Label>
          <Choice
            options={[
              { value: 'ask', label: 'Ask' },
              { value: 'auto', label: 'Accept' },
              { value: 'deny', label: 'Reject' },
            ]}
            value={policy}
            onChange={(value) => setPolicy(value as Policy)}
            palette={palette}
          />
          <Text style={{ fontSize: type.small, color: palette.textFaint, lineHeight: 17 }}>
            {policy === 'ask'
              ? 'Approve every transfer from a device that is not trusted.'
              : policy === 'auto'
                ? 'Accept files from any device on the network.'
                : 'Refuse files from any device that is not trusted.'}
          </Text>
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Network</Text>
          <Label palette={palette}>Parallel streams</Label>
          <Choice
            options={[2, 4, 8, 12, 16].map((value) => ({ value, label: String(value) }))}
            value={concurrency}
            onChange={setConcurrency}
            palette={palette}
          />
          <Text style={{ fontSize: type.small, color: palette.textMuted }}>
            QUIC udp/{status?.quic_port ?? '—'} · discovery udp/{status?.discovery_port ?? '—'}
          </Text>
          {addresses.length ? (
            <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6 }}>
              {addresses.map((ip) => (
                <Pressable
                  key={ip}
                  accessibilityRole="button"
                  onPress={() => {
                    void Clipboard.setStringAsync(`${ip}:${status?.quic_port ?? ''}`);
                    setNote(`Copied ${ip}`);
                  }}
                  style={{
                    paddingHorizontal: 9,
                    paddingVertical: 5,
                    borderRadius: 7,
                    backgroundColor: palette.surface,
                    borderWidth: 1,
                    borderColor: palette.border,
                  }}
                >
                  <Text style={{ fontSize: type.tiny, color: palette.textMuted }}>{ip}</Text>
                </Pressable>
              ))}
            </View>
          ) : null}
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Save folder</Text>
          <Text numberOfLines={1} style={{ fontSize: type.body, color: palette.text }}>
            {target.kind === 'downloads' ? defaultFolder : target.label}
          </Text>
          <Text style={{ fontSize: type.small, color: palette.textMuted, lineHeight: 17 }}>
            {target.kind === 'direct'
              ? 'The engine writes straight into this folder. A second file with the same name replaces the first.'
              : 'Finished files move here from the app folder. A second file with the same name replaces the first.'}
          </Text>
          <View style={{ flexDirection: 'row', gap: 8 }}>
            {supportsFolderPicker() ? (
              <Button
                label={target.kind === 'downloads' ? 'Choose folder' : 'Change folder'}
                variant="secondary"
                compact
                palette={palette}
                onPress={() => {
                  void chooseSaveFolder()
                    .then(async (picked) => {
                      if (!picked) return;
                      await onOutDir(sandbox);
                      setTarget(picked);
                      setNote(`Saving to ${picked.kind === 'folder' ? picked.label : defaultFolder}`);
                    })
                    .catch((cause: unknown) => {
                      setNote(cause instanceof Error ? cause.message : String(cause));
                    });
                }}
                style={{ flex: 1 }}
              />
            ) : null}
            {target.kind !== 'downloads' ? (
              <Button
                label="Use Downloads"
                variant="ghost"
                compact
                palette={palette}
                onPress={() => void useSandbox()}
                style={{ flex: 1 }}
              />
            ) : null}
          </View>

          {supportsDirectPath() ? (
            <View style={{ gap: 6, marginTop: 4 }}>
              <Text style={{ fontSize: type.small, color: palette.textMuted }}>
                Any folder path (needs all-files access)
              </Text>
              <TextInput
                value={path}
                onChangeText={setPath}
                placeholder="/storage/emulated/0/QuicDrop"
                placeholderTextColor={palette.textFaint}
                autoCapitalize="none"
                autoCorrect={false}
                style={inputStyle(palette)}
              />
              <View style={{ flexDirection: 'row', gap: 8 }}>
                {allFiles ? (
                  <Button
                    label="Write here"
                    variant="secondary"
                    compact
                    palette={palette}
                    disabled={!path.trim()}
                    onPress={() => {
                      const typed = path.trim();
                      if (!typed) return;
                      void onOutDir(typed)
                        .then(() => useDirectPath(typed, sandbox))
                        .then((next) => {
                          setTarget(next);
                          setNote(`Writing to ${typed}`);
                        })
                        .catch((cause: unknown) => {
                          setNote(cause instanceof Error ? cause.message : String(cause));
                        });
                    }}
                    style={{ flex: 1 }}
                  />
                ) : (
                  <Button
                    label="Allow all-files access"
                    variant="secondary"
                    compact
                    palette={palette}
                    onPress={() => {
                      void requestAllFilesAccess().then(() => {
                        setNote('Grant access, then return and tap again');
                      });
                    }}
                    style={{ flex: 1 }}
                  />
                )}
              </View>
            </View>
          ) : null}
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>Trusted devices</Text>
          {trust.length === 0 ? (
            <Text style={{ fontSize: type.small, color: palette.textMuted }}>None yet.</Text>
          ) : (
            <View style={{ backgroundColor: palette.surface, borderRadius: radius.md, borderWidth: 1, borderColor: palette.border }}>
              {trust.map((peer) => (
                <View
                  key={peer.device_id}
                  style={{
                    flexDirection: 'row',
                    alignItems: 'center',
                    gap: 10,
                    paddingHorizontal: 12,
                    paddingVertical: 10,
                  }}
                >
                  <Avatar name={peer.name} seed={peer.device_id} size={28} palette={palette} />
                  <View style={{ flex: 1 }}>
                    <Text numberOfLines={1} style={{ fontSize: type.body, color: palette.text }}>
                      {peer.name}
                    </Text>
                    <Text style={{ fontSize: type.tiny, color: palette.textMuted }}>
                      {timeAgo(peer.last_seen ?? 0)}
                    </Text>
                  </View>
                  <Pressable
                    accessibilityRole="button"
                    accessibilityLabel={`Forget ${peer.name}`}
                    hitSlop={10}
                    onPress={() => onForget(peer.device_id)}
                  >
                    <Ionicons name="trash-outline" size={16} color={palette.textFaint} />
                  </Pressable>
                </View>
              ))}
            </View>
          )}
        </View>

        <View style={{ gap: space.sm }}>
          <Text style={sectionTitle(palette)}>History</Text>
          <Row icon="trash-outline" label="Clear finished transfers" palette={palette} tone="danger" onPress={onClearHistory} />
        </View>

        <View style={{ gap: 4 }}>
          <Text style={sectionTitle(palette)}>About</Text>
          <Row icon="information-circle-outline" label="Version" value={status?.version ?? '—'} palette={palette} />
          <Row icon="phone-portrait-outline" label="Platform" value={status?.platform ?? '—'} palette={palette} />
          <Row icon="folder-outline" label="Config" value={status?.config_dir ?? '—'} palette={palette} />
        </View>
      </View>

      {note ? <Text style={{ color: palette.success, fontSize: type.small, marginBottom: 8 }}>{note}</Text> : null}
      <Button label="Save changes" onPress={save} loading={saving} palette={palette} />
      <View style={{ height: space.sm }} />
      <Button label="Close" variant="ghost" onPress={onClose} palette={palette} />
    </Sheet>
  );
}

