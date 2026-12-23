import type { Locale } from "@/lib/i18n";
import { LandingStory } from "@/components/landing/LandingStory";

interface HomePageProps {
  locale?: Locale;
}

export function HomePage({ locale = "en" }: HomePageProps) {
  return <LandingStory locale={locale} />;
}
