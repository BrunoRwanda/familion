import enBundle from "../../../locales/en.json";
import rwBundle from "../../../locales/rw.json";

export type Locale = "en" | "rw";

export type MarketingCopy = typeof enBundle.marketing;

const BUNDLES: Record<Locale, typeof enBundle> = {
  en: enBundle,
  rw: rwBundle,
};

export function getMarketingCopy(locale: Locale): MarketingCopy {
  return BUNDLES[locale]?.marketing ?? enBundle.marketing;
}

export function interpolate(
  template: string,
  params: Record<string, string | number>
): string {
  return template.replace(/\{(\w+)\}/g, (match, key: string) => {
    const val = params[key];
    return val !== undefined ? String(val) : match;
  });
}
