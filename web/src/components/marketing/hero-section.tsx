"use client";

import * as React from "react";
import { ArrowDownRight, ArrowRight, CheckCircle2, Lock, Wallet } from "lucide-react";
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
    <section className="relative overflow-hidden pt-8 pb-14 sm:pt-12 sm:pb-20 lg:pt-16">
      <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
        {/* Eyebrow Pill */}
        <Reveal className="mb-5 flex justify-start">
          <span className="inline-flex items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-plum px-4 py-1 text-xs font-extrabold tracking-widest text-editorial-paper uppercase shadow-[0_3px_0_0_var(--editorial-ink)]">
            <span className="size-2 rounded-full bg-editorial-gold" />
            {copy.eyebrow}
          </span>
        </Reveal>

        {/* Editorial Headline + Tucked Side Copy */}
        <Reveal
          delayMs={60}
          className="grid grid-cols-1 items-end gap-6 lg:grid-cols-12 lg:gap-8"
        >
          <div className="relative lg:col-span-7">
            <h1 className="font-display-condensed text-[clamp(4.1rem,12.5vw,9.4rem)] leading-[0.86] tracking-[-0.025em] text-editorial-ink select-none">
              <span className="block">{copy.headline_top}</span>
              <span className="relative mt-1 inline-block -rotate-1">
                <span
                  aria-hidden="true"
                  className="absolute inset-x-1 bottom-1.5 -z-10 h-4 rounded-md bg-editorial-gold sm:bottom-2.5 sm:h-7"
                />
                {copy.headline_bottom}
                <PeekingLionPaw className="absolute -top-6 -right-12 hidden rotate-12 sm:block" />
              </span>
            </h1>
          </div>

          <div className="flex flex-col items-start gap-5 lg:col-span-5 lg:pb-3">
            <p className="max-w-md text-base leading-relaxed font-semibold text-editorial-ink/82 sm:text-lg">
              {copy.subcopy}
            </p>
            <div className="flex flex-wrap items-center gap-3">
              <button
                type="button"
                onClick={onOpenQuickStart}
                className="editorial-pill-shadow inline-flex h-12 cursor-pointer items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-gold px-7 text-sm font-extrabold tracking-tight text-editorial-ink transition-all sm:text-base"
              >
                {copy.cta_primary}
                <ArrowRight className="size-4" />
              </button>
              <a
                href="#how-it-works"
                className="inline-flex h-12 items-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-paper px-5 text-sm font-extrabold text-editorial-ink transition-colors hover:bg-editorial-ink hover:text-editorial-paper"
              >
                {copy.cta_secondary}
                <ArrowDownRight className="size-4" />
              </a>
            </div>
          </div>
        </Reveal>

        {/* Centerpiece Royal Purple & Gold Lion Mascot Guarding Overflowing Vault */}
        <Reveal delayMs={140} className="relative mx-auto mt-6 max-w-5xl sm:mt-4">
          {/* Floating Live Callout Pills */}
          <div className="mb-4 flex flex-wrap items-center justify-center gap-2.5 sm:mb-0 sm:justify-between">
            <span className="animate-float-slow inline-flex items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-gold px-4 py-1.5 text-xs font-extrabold text-editorial-ink tabular-nums shadow-[0_3px_0_0_var(--editorial-ink)]">
              <Wallet className="size-3.5" />
              {copy.chip_vault}
            </span>

            <span className="inline-flex items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-aubergine px-4 py-1.5 text-xs font-bold text-editorial-paper shadow-[0_3px_0_0_var(--editorial-ink)]">
              <CheckCircle2 className="size-3.5 text-editorial-emerald" />
              {copy.chip_receipt}
            </span>

            <span className="animate-float-delayed inline-flex items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-paper px-4 py-1.5 text-xs font-extrabold text-editorial-ink shadow-[0_3px_0_0_var(--editorial-ink)]">
              <Lock className="size-3.5 text-editorial-plum" />
              {copy.chip_private}
            </span>
          </div>

          <div className="mx-auto max-w-4xl">
            <HeroVaultLionIllustration />
          </div>
        </Reveal>
      </div>
    </section>
  );
}
