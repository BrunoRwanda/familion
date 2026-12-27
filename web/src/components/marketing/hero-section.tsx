"use client";

import * as React from "react";
import { ArrowDownRight, ArrowRight } from "lucide-react";
import type { MarketingCopy } from "@/lib/i18n";
import { HeroVaultLionIllustration } from "./illustrations/hero-illustration";
import { PeekingLionPaw } from "./illustrations/peeking-mascots";
import { Reveal } from "./reveal";

interface HeroSectionProps {
  copy: MarketingCopy["hero"];
  onOpenQuickStart: () => void;
}

export function HeroSection({ copy, onOpenQuickStart }: HeroSectionProps) {
  return (
    <section className="relative overflow-hidden pt-6 pb-10 sm:pt-10 sm:pb-14">
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        {/* Stacked Massive Headline + Tucked Top-Right Subcopy & CTA */}
        <Reveal className="relative grid grid-cols-1 items-start gap-5 lg:grid-cols-12">
          <div className="relative text-center lg:col-span-8 lg:col-start-2">
            <h1 className="font-display-condensed text-[clamp(4.4rem,13vw,9.8rem)] leading-[0.84] tracking-[-0.03em] text-editorial-ink select-none">
              <span className="block">{copy.headline_top}</span>
              <span className="relative mt-0.5 inline-block -rotate-1">
                <span
                  aria-hidden="true"
                  className="absolute inset-x-1 bottom-1.5 -z-10 h-4 rounded-md bg-editorial-gold sm:bottom-2.5 sm:h-7"
                />
                {copy.headline_bottom}
                <PeekingLionPaw className="absolute -top-6 -right-12 hidden rotate-12 sm:block" />
              </span>
            </h1>
          </div>

          {/* Tucked Side Subcopy & CTA */}
          <div className="flex flex-col items-center gap-3.5 text-center lg:col-span-3 lg:items-start lg:pt-3 lg:text-left">
            <p className="max-w-xs text-sm leading-snug font-semibold text-editorial-ink/82">
              {copy.subcopy}
            </p>
            <div className="flex flex-wrap items-center justify-center gap-2 lg:justify-start">
              <button
                type="button"
                onClick={onOpenQuickStart}
                className="editorial-pill-shadow inline-flex h-10 cursor-pointer items-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-gold px-5 text-xs font-extrabold tracking-tight text-editorial-ink transition-all"
              >
                {copy.cta_primary}
                <ArrowRight className="size-3.5" />
              </button>
              <a
                href="#how-it-works"
                className="inline-flex h-10 items-center gap-1 rounded-full border-2 border-editorial-ink bg-editorial-paper px-4 text-xs font-extrabold text-editorial-ink transition-colors hover:bg-editorial-ink hover:text-editorial-paper"
              >
                {copy.cta_secondary}
                <ArrowDownRight className="size-3.5" />
              </a>
            </div>
          </div>
        </Reveal>

        {/* Centerpiece Lion Mascot & Overflowing Vault Tucked Directly Below Headline */}
        <Reveal className="relative mx-auto -mt-2 max-w-4xl sm:-mt-6">
          <HeroVaultLionIllustration />
        </Reveal>
      </div>
    </section>
  );
}
