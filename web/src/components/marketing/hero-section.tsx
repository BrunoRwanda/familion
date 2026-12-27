"use client";

import * as React from "react";
import { ArrowRight } from "lucide-react";
import type { MarketingCopy } from "@/lib/i18n";
import { Reveal } from "./reveal";

interface HeroSectionProps {
  copy: MarketingCopy["hero"];
  onOpenQuickStart: () => void;
}

export function HeroSection({ copy, onOpenQuickStart }: HeroSectionProps) {
  return (
    <section className="py-16 sm:py-24 lg:py-28">
      <div className="mx-auto max-w-6xl px-5 sm:px-8">
        <div className="grid grid-cols-1 items-center gap-12 lg:grid-cols-12 lg:gap-14">
          {/* Left: Ultra-Heavy Display Headline + One Sentence + One Gold CTA */}
          <Reveal className="lg:col-span-6">
            <h1 className="font-display-condensed text-[clamp(4rem,10vw,7.5rem)] leading-[0.88] tracking-[-0.025em] text-editorial-ink">
              <span className="block">{copy.headline_top}</span>
              <span className="block">{copy.headline_bottom}</span>
            </h1>

            <p className="mt-6 max-w-md text-base leading-relaxed font-medium text-editorial-ink/75 sm:text-lg">
              {copy.subcopy}
            </p>

            <div className="mt-8">
              <button
                type="button"
                onClick={onOpenQuickStart}
                className="inline-flex h-12 cursor-pointer items-center gap-2 rounded-full bg-editorial-gold px-7 text-sm font-bold tracking-tight text-editorial-ink transition-opacity hover:opacity-90 sm:text-base"
              >
                {copy.cta_primary}
                <ArrowRight className="size-4" />
              </button>
            </div>
          </Reveal>

          {/* Right: Clean Realistic Dark-Purple Familion App UI Preview */}
          <Reveal delayMs={90} className="lg:col-span-6">
            <div className="editorial-hairline-dark rounded-3xl bg-editorial-plum p-5 text-editorial-paper sm:p-7">
              {/* Signature Sunflower Gold Net Worth Card with Rich Mustard Strip */}
              <div className="overflow-hidden rounded-2xl bg-editorial-gold text-editorial-ink">
                <div className="p-5 sm:p-6">
                  <span className="text-xs font-bold tracking-wide text-editorial-ink/75 uppercase">
                    {copy.net_worth_label}
                  </span>
                  <div className="mt-2 text-3xl font-extrabold tracking-tight tabular-nums sm:text-4xl">
                    $84,920.50
                  </div>
                </div>
                <div className="flex items-center justify-between bg-editorial-mustard px-5 py-2.5 text-xs font-bold text-editorial-ink sm:px-6">
                  <span>{copy.safe_to_spend_label}</span>
                  <span className="tabular-nums">{copy.safe_to_spend_value}</span>
                </div>
              </div>

              {/* Budget Progress • 80% Used */}
              <div className="editorial-hairline-dark mt-4 rounded-2xl bg-editorial-aubergine p-4 sm:p-5">
                <div className="flex items-center justify-between text-xs font-semibold">
                  <span className="text-editorial-paper/90">
                    {copy.budget_progress_label}
                  </span>
                  <span className="text-editorial-gold tabular-nums">80%</span>
                </div>
                <div className="mt-3 h-2 w-full overflow-hidden rounded-full bg-editorial-plum">
                  <div className="h-full w-4/5 rounded-full bg-editorial-gold" />
                </div>
              </div>

              {/* Clean Spent / Saved Cards */}
              <div className="mt-4 grid grid-cols-2 gap-4">
                <div className="editorial-hairline-dark rounded-2xl bg-editorial-aubergine p-4 sm:p-5">
                  <span className="text-xs font-semibold text-editorial-paper/65">
                    {copy.spent_label}
                  </span>
                  <p className="mt-1.5 text-xl font-bold text-editorial-paper tabular-nums sm:text-2xl">
                    $3,840.00
                  </p>
                  <p className="mt-1 text-xs text-editorial-paper/55">
                    {copy.spent_sub}
                  </p>
                </div>

                <div className="editorial-hairline-dark rounded-2xl bg-editorial-aubergine p-4 sm:p-5">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs font-semibold text-editorial-paper/65">
                      {copy.saved_label}
                    </span>
                    <span className="text-xs font-bold text-editorial-emerald tabular-nums">
                      {copy.saved_badge}
                    </span>
                  </div>
                  <p className="mt-1.5 text-xl font-bold text-editorial-paper tabular-nums sm:text-2xl">
                    $14,200.00
                  </p>
                  <div className="mt-3 h-1.5 w-full overflow-hidden rounded-full bg-editorial-plum">
                    <div className="h-full w-[76%] rounded-full bg-editorial-emerald" />
                  </div>
                </div>
              </div>
            </div>
          </Reveal>
        </div>

        {/* Quiet Borderless Single-Line Strip of 5 Household Uses */}
        <Reveal delayMs={140} className="mt-14 border-t border-editorial-plum/10 pt-8 sm:mt-20">
          <ul className="flex flex-wrap items-center justify-center gap-x-3 gap-y-2 text-center text-sm font-medium text-editorial-ink/60">
            {copy.uses_list.map((use, idx) => (
              <React.Fragment key={use}>
                <li>{use}</li>
                {idx < copy.uses_list.length - 1 ? (
                  <li aria-hidden="true" className="text-editorial-ink/30">
                    ·
                  </li>
                ) : null}
              </React.Fragment>
            ))}
          </ul>
        </Reveal>
      </div>
    </section>
  );
}
