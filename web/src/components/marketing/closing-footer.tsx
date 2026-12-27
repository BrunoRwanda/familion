"use client";

import * as React from "react";
import { ArrowRight } from "lucide-react";
import { interpolate, type MarketingCopy } from "@/lib/i18n";
import { FamilionBrandLockup } from "./brand-logo";
import { Reveal } from "./reveal";

interface ClosingFooterProps {
  closingCopy: MarketingCopy["closing"];
  navCopy: MarketingCopy["nav"];
  onOpenQuickStart: () => void;
}

export function ClosingFooter({
  closingCopy,
  navCopy,
  onOpenQuickStart,
}: ClosingFooterProps) {
  return (
    <div id="start" className="scroll-mt-20 pt-12">
      {/* Oversized Display Type "OWN IT." + Flat Sunflower Gold CTA Bar */}
      <section className="px-5 sm:px-8">
        <div className="mx-auto max-w-6xl">
          <Reveal>
            <div className="flex flex-col items-start justify-between gap-6 rounded-3xl bg-editorial-gold px-7 py-8 text-editorial-ink sm:flex-row sm:items-center sm:px-10 sm:py-10">
              <h2 className="font-display-condensed text-3xl text-editorial-ink sm:text-4xl">
                {closingCopy.banner_title}
              </h2>
              <button
                type="button"
                onClick={onOpenQuickStart}
                className="inline-flex h-12 shrink-0 cursor-pointer items-center gap-2 rounded-full bg-editorial-ink px-7 text-sm font-bold text-editorial-paper transition-opacity hover:opacity-90"
              >
                {closingCopy.banner_cta}
                <ArrowRight className="size-4" />
              </button>
            </div>
          </Reveal>
        </div>

        <div
          aria-hidden="true"
          className="pointer-events-none mt-8 flex justify-center overflow-hidden"
        >
          <span className="font-display-condensed block translate-y-[10%] text-center text-[clamp(5.2rem,22vw,18rem)] leading-[0.82] tracking-[-0.03em] whitespace-nowrap text-editorial-ink select-none">
            {closingCopy.giant_word}
          </span>
        </div>
      </section>

      {/* Sleek Pure Obsidian Footer */}
      <footer className="bg-editorial-ink py-14 text-editorial-paper">
        <div className="mx-auto max-w-6xl px-5 sm:px-8">
          <div className="flex flex-col items-start justify-between gap-8 border-b border-white/10 pb-10 sm:flex-row sm:items-center">
            <div className="space-y-2">
              <a href="#top" className="inline-flex">
                <FamilionBrandLockup tone="dark" />
              </a>
              <p className="text-sm text-editorial-paper/60">
                {closingCopy.footer_tagline}
              </p>
            </div>

            <nav
              aria-label="Footer"
              className="flex flex-wrap items-center gap-6 text-sm font-medium text-editorial-paper/70"
            >
              <a
                href="#how-it-works"
                className="transition-colors hover:text-editorial-gold"
              >
                {navCopy.how_it_works}
              </a>
              <a
                href="#privacy"
                className="transition-colors hover:text-editorial-gold"
              >
                {navCopy.privacy}
              </a>
              <a
                href="#start"
                className="transition-colors hover:text-editorial-gold"
              >
                {navCopy.start}
              </a>
            </nav>
          </div>

          <p className="pt-8 text-xs text-editorial-paper/50">
            {interpolate(closingCopy.copyright, { year: 2026 })}
          </p>
        </div>
      </footer>
    </div>
  );
}
