/**
 * Familion 10-color royal-purple-gold palette tokens for Three.js materials & lighting.
 * Strictly sourced from AGENTS.md Rule 3.
 */
export const BRAND_HEX = {
  darkCanvas: 0x0b090a,
  darkSurface: 0x161a1d,
  primaryDeep: 0x362958,
  primaryPressed: 0x4e3d7a,
  primary: 0x634f96,
  primaryHover: 0x7862b0,
  accentGold: 0xffc607,
  textMuted: 0xb1a7a6,
  lightBorder: 0xd3d3d3,
  lightCanvas: 0xf5f3f4,
  lightSurface: 0xffffff,
  success: 0x2a9d8f,
  warning: 0xe76f51,
} as const;

export const BRAND_CSS = {
  darkCanvas: "#0b090a",
  darkSurface: "#161a1d",
  primaryDeep: "#362958",
  primaryPressed: "#4e3d7a",
  primary: "#634f96",
  primaryHover: "#7862b0",
  accentGold: "#ffc607",
  textMuted: "#b1a7a6",
  lightBorder: "#d3d3d3",
  lightCanvas: "#f5f3f4",
  lightSurface: "#ffffff",
  success: "#2a9d8f",
  warning: "#e76f51",
} as const;

export interface SceneThemeTokens {
  isDark: boolean;
  fogColor: number;
  ambientColor: number;
  ambientIntensity: number;
  keyLightColor: number;
  keyLightIntensity: number;
  rimLightColor: number;
  rimLightIntensity: number;
  fillLightColor: number;
  fillLightIntensity: number;
  pearlColor: number;
  ringColor: number;
  ringOpacity: number;
  floorHaloOpacity: number;
}

export function getSceneThemeTokens(isDark: boolean): SceneThemeTokens {
  if (isDark) {
    return {
      isDark: true,
      fogColor: BRAND_HEX.darkCanvas,
      ambientColor: BRAND_HEX.lightCanvas,
      ambientIntensity: 0.72,
      keyLightColor: BRAND_HEX.lightSurface,
      keyLightIntensity: 2.35,
      rimLightColor: BRAND_HEX.accentGold,
      rimLightIntensity: 2.8,
      fillLightColor: BRAND_HEX.primaryDeep,
      fillLightIntensity: 1.4,
      pearlColor: BRAND_HEX.lightCanvas,
      ringColor: BRAND_HEX.accentGold,
      ringOpacity: 0.42,
      floorHaloOpacity: 0.46,
    };
  }

  return {
    isDark: false,
    fogColor: BRAND_HEX.lightCanvas,
    ambientColor: BRAND_HEX.lightSurface,
    ambientIntensity: 0.95,
    keyLightColor: BRAND_HEX.lightSurface,
    keyLightIntensity: 2.15,
    rimLightColor: BRAND_HEX.primary,
    rimLightIntensity: 1.9,
    fillLightColor: BRAND_HEX.lightBorder,
    fillLightIntensity: 1.1,
    pearlColor: BRAND_HEX.lightSurface,
    ringColor: BRAND_HEX.primary,
    ringOpacity: 0.32,
    floorHaloOpacity: 0.34,
  };
}
