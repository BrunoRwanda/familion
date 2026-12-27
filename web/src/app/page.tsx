"use client";

import * as React from "react";
import { getMarketingCopy, type Locale } from "@/lib/i18n";
import { ClosingFooter } from "@/components/marketing/closing-footer";
import { HeroSection } from "@/components/marketing/hero-section";
import { MarketingHeader } from "@/components/marketing/marketing-header";
import { ProductShowcase } from "@/components/marketing/product-showcase";
import { QuickStartModal } from "@/components/marketing/quick-start-modal";
import { SetupTrustSection } from "@/components/marketing/setup-trust-section";

export default function HomePage() {
  const [locale, setLocale] = React.useState<Locale>("en");
  const [modalOpen, setModalOpen] = React.useState<boolean>(false);
  const [modalSession, setModalSession] = React.useState<number>(0);

  const copy = getMarketingCopy(locale);

  const openQuickStart = () => {
    setModalSession((prev) => prev + 1);
    setModalOpen(true);
  };

  return (
    <div
      id="top"
      className="min-h-screen bg-editorial-canvas text-editorial-ink selection:bg-editorial-gold selection:text-editorial-ink"
    >
      {/* 1. Minimal Sticky Header */}
      <MarketingHeader
        locale={locale}
        onLocaleChange={setLocale}
        onOpenQuickStart={openQuickStart}
        copy={copy.nav}
      />

      <main>
        {/* 2. Confident Editorial Hero + Signature Net Worth Preview + 5-Use Strip */}
        <HeroSection copy={copy.hero} onOpenQuickStart={openQuickStart} />

        {/* 3. Interactive Product Showcase ("POOL IT. TRACK IT. SETTLE IT.") */}
        <ProductShowcase copy={copy.showcase} />

        {/* 4. Quiet Two-Column "Simple Setup & Built for Trust" Band */}
        <SetupTrustSection copy={copy.setup_trust} />
      </main>

      {/* 5. Bold Closing Display ("OWN IT.") & Minimal Obsidian Footer */}
      <ClosingFooter
        closingCopy={copy.closing}
        navCopy={copy.nav}
        onOpenQuickStart={openQuickStart}
      />

      {/* Minimal Quick-Start Modal (+250 default phone + Google) */}
      <QuickStartModal
        key={modalSession}
        open={modalOpen}
        onOpenChange={setModalOpen}
        copy={copy.modal}
      />
    </div>
  );
}
