"use client";

import * as React from "react";
import { getMarketingCopy, type Locale } from "@/lib/i18n";
import { ClosingFooter } from "@/components/marketing/closing-footer";
import { EcosystemSection } from "@/components/marketing/ecosystem-section";
import { GoalsStrip } from "@/components/marketing/goals-strip";
import { HeroSection } from "@/components/marketing/hero-section";
import { MarketingHeader } from "@/components/marketing/marketing-header";
import { OnboardingTrustSections } from "@/components/marketing/onboarding-trust-sections";
import {
  QuickStartModal,
  type QuickStartIntent,
} from "@/components/marketing/quick-start-modal";
import { ShowcaseRows } from "@/components/marketing/showcase-rows";
import { StepsCarousel } from "@/components/marketing/steps-carousel";

export default function HomePage() {
  const [locale, setLocale] = React.useState<Locale>("en");
  const [modalOpen, setModalOpen] = React.useState<boolean>(false);
  const [modalSession, setModalSession] = React.useState<number>(0);
  const [modalIntent, setModalIntent] =
    React.useState<QuickStartIntent>("family");
  const [presetVaultName, setPresetVaultName] = React.useState<string>("");

  const copy = getMarketingCopy(locale);

  const openQuickStart = (
    intent: QuickStartIntent = "family",
    vaultPreset = ""
  ) => {
    setModalIntent(intent);
    setPresetVaultName(vaultPreset);
    setModalSession((prev) => prev + 1);
    setModalOpen(true);
  };

  return (
    <div
      id="top"
      className="min-h-screen bg-editorial-canvas text-editorial-ink selection:bg-editorial-gold selection:text-editorial-ink"
    >
      {/* 1. Sticky Minimal Header */}
      <MarketingHeader
        locale={locale}
        onLocaleChange={setLocale}
        onOpenQuickStart={() => openQuickStart("family")}
        copy={copy.nav}
      />

      <main>
        {/* 2. Hero Section ("QUIT GUESSIN'.") */}
        <HeroSection
          copy={copy.hero}
          onOpenQuickStart={() => openQuickStart("family")}
        />

        {/* 3. Household Goals Strip ("THE PART WHERE FAMILIES KEEP RECEIPTS") */}
        <GoalsStrip
          copy={copy.goals}
          onLaunchGoalVault={(goalTitle) => openQuickStart("family", goalTitle)}
        />

        {/* 4. Interactive 3-Step Carousel ("POOL IT. TRACK IT. SETTLE IT.") */}
        <StepsCarousel copy={copy.carousel} />

        {/* 5. Mid-Page Manifesto + 6. 3 Alternating Deep-Dive UI Showcase Rows */}
        <ShowcaseRows
          manifestoCopy={copy.manifesto}
          copy={copy.showcase}
          statusConfirmedLabel={copy.carousel.status_confirmed}
          onOpenQuickStart={(intent) => openQuickStart(intent)}
        />

        {/* 7. Centered Ecosystem Section ("FOR HOWEVER YOUR FAMILY MOVES MONEY") */}
        <EcosystemSection
          copy={copy.ecosystem}
          onOpenQuickStart={(intent) => openQuickStart(intent)}
        />

        {/* 8. Quick Onboarding ("GET STARTED IN MINUTES") + 9. Trust & Privacy */}
        <OnboardingTrustSections
          onboardingCopy={copy.onboarding}
          trustCopy={copy.trust}
          onOpenQuickStart={(intent) => openQuickStart(intent)}
        />
      </main>

      {/* 10. Massive Closing Display Banner ("OWN IT.") & Solid Obsidian Footer */}
      <ClosingFooter
        closingCopy={copy.closing}
        navCopy={copy.nav}
        goalsCopy={copy.goals}
        trustCopy={copy.trust}
        locale={locale}
        onLocaleChange={setLocale}
        onOpenQuickStart={() => openQuickStart("family")}
      />

      {/* Interactive Single-Page Quick-Start Modal (+250 default phone + Google) */}
      <QuickStartModal
        key={modalSession}
        open={modalOpen}
        onOpenChange={setModalOpen}
        intent={modalIntent}
        presetVaultName={presetVaultName}
        copy={copy.modal}
      />
    </div>
  );
}
