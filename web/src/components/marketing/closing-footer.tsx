"use client";

import * as React from "react";
import { ArrowRight, Check, Globe, Link2, Share2 } from "lucide-react";
import { toast } from "@/components/ui/toast";
import { interpolate, type Locale, type MarketingCopy } from "@/lib/i18n";
import { FamilionBrandLockup } from "./brand-logo";
import { FooterMiniLion } from "./illustrations/peeking-mascots";
import { Reveal } from "./reveal";

interface ClosingFooterProps {
  closingCopy: MarketingCopy["closing"];
  navCopy: MarketingCopy["nav"];
  goalsCopy: MarketingCopy["goals"];
  trustCopy: MarketingCopy["trust"];
  locale: Locale;
  onLocaleChange: (locale: Locale) => void;
  onOpenQuickStart: () => void;
}

export function ClosingFooter({
  closingCopy,
  navCopy,
  goalsCopy,
  trustCopy,
  locale,
  onLocaleChange,
  onOpenQuickStart,
}: ClosingFooterProps) {
  const [copiedLink, setCopiedLink] = React.useState(false);

  const handleCopyShareLink = () => {
    const url =
      typeof window !== "undefined" ? window.location.href : "https://familion.app";
    void navigator.clipboard?.writeText(url);
    setCopiedLink(true);
    setTimeout(() => setCopiedLink(false), 1800);
    toast({
      type: "success",
      title: closingCopy.link_copy_invite,
      description: closingCopy.link_copied_toast,
    });
  };

  return (
    <div className="pt-8">
      {/* ==================== FLOATING SUNFLOWER GOLD CTA BANNER + GIANT "OWN IT." ==================== */}
      <section className="relative overflow-hidden px-4 pt-6 sm:px-6 lg:px-8">
        <div className="mx-auto max-w-5xl">
          <Reveal>
            <div className="relative z-20 flex flex-col items-center justify-between gap-6 rounded-3xl border-[3px] border-editorial-ink bg-editorial-gold p-7 text-center text-editorial-ink shadow-[0_10px_0_0_var(--editorial-ink)] sm:p-10 md:flex-row md:text-left">
              <div className="space-y-1.5">
                <h2 className="font-display-condensed text-3xl leading-none text-editorial-ink sm:text-4xl">
                  {closingCopy.banner_title}
                </h2>
                <p className="text-sm font-bold text-editorial-ink/80 sm:text-base">
                  {closingCopy.banner_sub}
                </p>
              </div>
              <button
                type="button"
                onClick={onOpenQuickStart}
                className="inline-flex h-13 shrink-0 cursor-pointer items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-ink px-7 text-sm font-extrabold text-editorial-gold transition-transform hover:-translate-y-0.5 sm:text-base"
              >
                {closingCopy.banner_cta}
                <ArrowRight className="size-4" />
              </button>
            </div>
          </Reveal>
        </div>

        {/* Edge-to-Edge Giant Ultra-Bold Display Wordmark Overlapping Into Footer */}
        <div
          aria-hidden="true"
          className="pointer-events-none relative z-10 -mt-5 flex justify-center overflow-hidden sm:-mt-8"
        >
          <span className="font-display-condensed block translate-y-[10%] text-center text-[clamp(5.4rem,22vw,18.5rem)] leading-[0.82] tracking-[-0.03em] whitespace-nowrap text-editorial-ink select-none">
            {closingCopy.giant_word}
          </span>
        </div>
      </section>

      {/* ==================== PURE OBSIDIAN SOLID FOOTER ==================== */}
      <footer className="relative bg-editorial-ink pt-14 pb-10 text-editorial-paper">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
          <div className="grid grid-cols-1 gap-10 pb-12 md:grid-cols-12">
            {/* Brand Column */}
            <div className="space-y-4 md:col-span-5">
              <a href="#top" className="group inline-flex">
                <FamilionBrandLockup tone="dark" />
              </a>
              <p className="max-w-sm text-sm leading-relaxed text-editorial-paper/72">
                {closingCopy.footer_tagline}
              </p>

              {/* Social & Share Icon Row */}
              <div className="flex flex-wrap items-center gap-2.5 pt-1">
                <button
                  type="button"
                  onClick={handleCopyShareLink}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-full border border-editorial-violet bg-editorial-aubergine px-3.5 py-1.5 text-xs font-bold text-editorial-paper transition-colors hover:border-editorial-gold hover:text-editorial-gold"
                >
                  {copiedLink ? (
                    <Check className="size-3.5 text-editorial-emerald" />
                  ) : (
                    <Link2 className="size-3.5 text-editorial-gold" />
                  )}
                  {closingCopy.link_copy_invite}
                </button>

                <button
                  type="button"
                  aria-label="Share Familion"
                  onClick={handleCopyShareLink}
                  className="inline-flex size-8 cursor-pointer items-center justify-center rounded-full border border-editorial-violet bg-editorial-aubergine text-editorial-paper transition-colors hover:border-editorial-gold hover:text-editorial-gold"
                >
                  <Share2 className="size-3.5" />
                </button>

                <button
                  type="button"
                  onClick={() =>
                    onLocaleChange(locale === "en" ? "rw" : "en")
                  }
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-full border border-editorial-violet bg-editorial-aubergine px-3 py-1.5 text-xs font-extrabold text-editorial-gold transition-colors hover:bg-editorial-plum"
                >
                  <Globe className="size-3.5" />
                  {locale === "en" ? "EN -> RW" : "RW -> EN"}
                </button>
              </div>
            </div>

            {/* Single-Page Smooth-Scroll Anchor Columns */}
            <div className="grid grid-cols-2 gap-8 sm:grid-cols-3 md:col-span-7">
              <div className="space-y-3">
                <h3 className="text-xs font-extrabold tracking-widest text-editorial-gold uppercase">
                  {closingCopy.col_product}
                </h3>
                <ul className="space-y-2 text-sm font-medium text-editorial-paper/75">
                  <li>
                    <a
                      href="#how-it-works"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {navCopy.how_it_works}
                    </a>
                  </li>
                  <li>
                    <a
                      href="#features"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {navCopy.features}
                    </a>
                  </li>
                  <li>
                    <a
                      href="#quick-setup"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {navCopy.quick_setup}
                    </a>
                  </li>
                  <li>
                    <button
                      type="button"
                      onClick={onOpenQuickStart}
                      className="cursor-pointer text-left font-bold text-editorial-gold hover:underline"
                    >
                      {navCopy.start_free_vault}
                    </button>
                  </li>
                </ul>
              </div>

              <div className="space-y-3">
                <h3 className="text-xs font-extrabold tracking-widest text-editorial-gold uppercase">
                  {closingCopy.col_flows}
                </h3>
                <ul className="space-y-2 text-sm font-medium text-editorial-paper/75">
                  <li>
                    <a
                      href="#features"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {goalsCopy.school_fees}
                    </a>
                  </li>
                  <li>
                    <a
                      href="#features"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {goalsCopy.family_loans}
                    </a>
                  </li>
                  <li>
                    <a
                      href="#features"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {goalsCopy.cash_handovers}
                    </a>
                  </li>
                  <li>
                    <a
                      href="#features"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {goalsCopy.diaspora_transfers}
                    </a>
                  </li>
                </ul>
              </div>

              <div className="space-y-3">
                <h3 className="text-xs font-extrabold tracking-widest text-editorial-gold uppercase">
                  {closingCopy.col_security}
                </h3>
                <ul className="space-y-2 text-sm font-medium text-editorial-paper/75">
                  <li>
                    <a
                      href="#trust"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {trustCopy.badge_private}
                    </a>
                  </li>
                  <li>
                    <a
                      href="#trust"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {trustCopy.badge_audit}
                    </a>
                  </li>
                  <li>
                    <a
                      href="#trust"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {trustCopy.badge_roles}
                    </a>
                  </li>
                  <li>
                    <a
                      href="#trust"
                      className="transition-colors hover:text-editorial-gold"
                    >
                      {trustCopy.badge_offline}
                    </a>
                  </li>
                </ul>
              </div>
            </div>
          </div>

          {/* Bottom Bar with Cute Mini Purple-and-Gold Lion Mascot in Bottom-Left Corner */}
          <div className="flex flex-col items-start justify-between gap-6 border-t border-editorial-violet/35 pt-8 sm:flex-row sm:items-end">
            <div className="flex items-end gap-4">
              <FooterMiniLion className="-mb-2 shrink-0" />
              <p className="pb-2 text-xs font-semibold text-editorial-paper/65">
                {interpolate(closingCopy.copyright, { year: 2026 })}
              </p>
            </div>

            <a
              href="#top"
              className="inline-flex items-center gap-1.5 rounded-full border border-editorial-violet bg-editorial-aubergine px-4 py-2 text-xs font-extrabold text-editorial-gold transition-colors hover:bg-editorial-plum"
            >
              FAMILION
            </a>
          </div>
        </div>
      </footer>
    </div>
  );
}
