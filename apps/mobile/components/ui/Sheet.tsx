import { ReactNode } from 'react';
import { Modal, Pressable, ScrollView, Text, View } from 'react-native';

import { radius, space, type, type Palette } from '../../lib/theme';

export function Sheet({
  visible,
  onClose,
  children,
  palette,
  title,
  subtitle,
  scroll = true,
}: {
  visible: boolean;
  onClose: () => void;
  children: ReactNode;
  palette: Palette;
  title?: string;
  subtitle?: string;
  scroll?: boolean;
}) {
  return (
    <Modal
      visible={visible}
      transparent
      animationType="slide"
      onRequestClose={onClose}
      statusBarTranslucent
    >
      <View style={{ flex: 1, backgroundColor: palette.scrim, justifyContent: 'flex-end' }}>
        <Pressable style={{ flex: 1 }} onPress={onClose} accessibilityLabel="Close" />
        <View
          style={{
            backgroundColor: palette.bg,
            borderTopLeftRadius: radius.xl,
            borderTopRightRadius: radius.xl,
            paddingTop: space.md,
            paddingBottom: space.xxl,
            maxHeight: '86%',
          }}
        >
          <View
            style={{
              alignSelf: 'center',
              width: 42,
              height: 4,
              borderRadius: 2,
              backgroundColor: palette.border,
              marginBottom: space.md,
            }}
          />
          {title ? (
            <View style={{ paddingHorizontal: space.xl, paddingBottom: space.sm }}>
              <Text style={{ fontSize: type.h1, fontWeight: '700', color: palette.text }}>{title}</Text>
              {subtitle ? (
                <Text style={{ fontSize: type.small, color: palette.textMuted, marginTop: 4 }}>
                  {subtitle}
                </Text>
              ) : null}
            </View>
          ) : null}
          {scroll ? (
            <ScrollView
              contentContainerStyle={{ paddingHorizontal: space.xl, paddingVertical: space.sm }}
              keyboardShouldPersistTaps="handled"
              showsVerticalScrollIndicator={false}
            >
              {children}
            </ScrollView>
          ) : (
            <View style={{ paddingHorizontal: space.xl }}>{children}</View>
          )}
        </View>
      </View>
    </Modal>
  );
}
