/** Colour tokens shared by every screen; both modes are hand-tuned, not inverted. */

import { useColorScheme } from 'react-native';

export interface Palette {
  bg: string;
  surface: string;
  surfaceAlt: string;
  border: string;
  text: string;
  textMuted: string;
  textFaint: string;
  accent: string;
  accentSoft: string;
  accentInk: string;
  success: string;
  successSoft: string;
  warning: string;
  warningSoft: string;
  danger: string;
  dangerSoft: string;
  scrim: string;
  dark: boolean;
}

const light: Palette = {
  bg: '#F5F5F7',
  surface: '#FFFFFF',
  surfaceAlt: '#EFEFF2',
  border: '#E3E3E8',
  text: '#16161A',
  textMuted: '#6B6B73',
  textFaint: '#9B9BA3',
  accent: '#0B7A55',
  accentSoft: '#E2F1EB',
  accentInk: '#FFFFFF',
  success: '#1C8F4A',
  successSoft: '#E4F5EA',
  warning: '#9A6700',
  warningSoft: '#FFF3D6',
  danger: '#C9302C',
  dangerSoft: '#FFECEA',
  scrim: 'rgba(14, 14, 18, 0.42)',
  dark: false,
};

const dark: Palette = {
  bg: '#101013',
  surface: '#1A1A1F',
  surfaceAlt: '#232329',
  border: '#2E2E36',
  text: '#F3F3F7',
  textMuted: '#A2A2AC',
  textFaint: '#75757F',
  accent: '#31C98A',
  accentSoft: '#12352A',
  accentInk: '#08130E',
  success: '#3AD76A',
  successSoft: '#123420',
  warning: '#FFD24A',
  warningSoft: '#33280D',
  danger: '#FF6A60',
  dangerSoft: '#3A1B18',
  scrim: 'rgba(0, 0, 0, 0.58)',
  dark: true,
};

export function usePalette(): Palette {
  const scheme = useColorScheme();
  return scheme === 'dark' ? dark : light;
}

export const radius = { sm: 8, md: 12, lg: 18, xl: 26 };

export const space = { xs: 4, sm: 8, md: 12, lg: 16, xl: 22, xxl: 30 };

export const type = {
  title: 28,
  h1: 20,
  h2: 16,
  body: 14,
  small: 12,
  tiny: 11,
};

/** Stable avatar tint per device id, matching the desktop window. */
export function avatarColor(seed: string, palette: Palette): string {
  let hue = 0;
  for (let index = 0; index < seed.length; index += 1) {
    hue = (hue * 31 + seed.charCodeAt(index)) % 360;
  }
  return palette.dark
    ? `hsl(${hue}, 32%, 26%)`
    : `hsl(${hue}, 62%, 90%)`;
}

export function avatarInk(seed: string, palette: Palette): string {
  let hue = 0;
  for (let index = 0; index < seed.length; index += 1) {
    hue = (hue * 31 + seed.charCodeAt(index)) % 360;
  }
  return palette.dark ? palette.text : `hsl(${hue}, 48%, 26%)`;
}
