"use client";

import * as React from "react";
import {
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  Landmark,
  Smartphone,
  Wallet,
} from "lucide-react";
import type { MarketingCopy } from "@/lib/i18n";
import { Reveal } from "./reveal";

interface StepsCarouselProps {
  copy: MarketingCopy["carousel"];
}

export function StepsCarousel({ copy }: StepsCarouselProps) {
  // Default to index 1 ("TRACK IT.") centered between "POOL IT." and "SETTLE IT."
  const [activeIndex, setActiveIndex] = React.useState<number>(1);

  const steps = React.useMemo(
    () => [
      {
        index: 0,
        word: copy.step0_word,
        badge: copy.step0_badge,
        caption: copy.step0_caption,
        cardTitle: copy.step0_card_title,
        cardTarget: copy.step0_card_target,
        heroAmount: "$9,840.00",
        progressPct: 82,
        rows: [
          {
            name: copy.step0_row1_name,
            meta: copy.step0_row1_meta,
            amount: "+$4,200.00",
            status: copy.status_confirmed,
            icon: Landmark,
          },
          {
            name: copy.step0_row2_name,
            meta: copy.step0_row2_meta,
            amount: "+$3,640.00",
            status: copy.status_confirmed,
            icon: Smartphone,
          },
          {
            name: copy.step0_row3_name,
            meta: copy.step0_row3_meta,
            amount: "+$2,000.00",
            status: copy.status_confirmed,
            icon: Wallet,
          },
        ],
      },
      {
        index: 1,
        word: copy.step1_word,
        badge: copy.step1_badge,
        caption: copy.step1_caption,
        cardTitle: copy.step1_card_title,
        cardTarget: copy.step1_card_target,
        heroAmount: "$84,920.50",
        progressPct: 88,
        rows: [
          {
            name: copy.step1_row1_name,
            meta: copy.step1_row1_meta,
            amount: "$68,400.00",
            status: copy.status_synced,
            icon: Landmark,
          },
          {
            name: copy.step1_row2_name,
            meta: copy.step1_row2_meta,
            amount: "$11,920.50",
            status: copy.status_synced,
            icon: Smartphone,
          },
          {
            name: copy.step1_row3_name,
            meta: copy.step1_row3_meta,
            amount: "$4,600.00",
            status: copy.status_confirmed,
            icon: Wallet,
          },
        ],
      },
      {
        index: 2,
        word: copy.step2_word,
        badge: copy.step2_badge,
        caption: copy.step2_caption,
        cardTitle: copy.step2_card_title,
        cardTarget: copy.step2_card_target,
        heroAmount: "$3,450.00",
        progressPct: 92,
        rows: [
          {
            name: copy.step2_row1_name,
            meta: copy.step2_row1_meta,
            amount: "$1,500.00",
            status: copy.status_confirmed,
            icon: CheckCircle2,
          },
          {
            name: copy.step2_row2_name,
            meta: copy.step2_row2_meta,
            amount: "$1,200.00",
            status: copy.status_active,
            icon: Smartphone,
          },
          {
            name: copy.step2_row3_name,
            meta: copy.step2_row3_meta,
            amount: "$750.00",
            status: copy.status_confirmed,
            icon: CheckCircle2,
          },
        ],
      },
    ],
    [copy]
  );

  const goPrev = () =>
    setActiveIndex((prev) => (prev - 1 + steps.length) % steps.length);
  const goNext = () => setActiveIndex((prev) => (prev + 1) % steps.length);

  const leftIndex = (activeIndex - 1 + steps.length) % steps.length;
  const rightIndex = (activeIndex + 1) % steps.length;
  const orderedSlots = [
    { step: steps[leftIndex], position: "left" as const },
    { step: steps[activeIndex], position: "center" as const },
    { step: steps[rightIndex], position: "right" as const },
  ];

  const activeStep = steps[activeIndex];

  return (
    <section
      id="how-it-works"
      className="scroll-mt-20 overflow-hidden py-16 sm:py-24"
    >
      <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
        {/* Eyebrow */}
        <Reveal className="mb-4 flex justify-center">
          <span className="inline-flex items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-paper px-4 py-1 text-xs font-extrabold tracking-widest text-editorial-ink uppercase">
            {copy.eyebrow}
          </span>
        </Reveal>

        {/* Giant Interactive Display Header Row: POOL IT.  TRACK IT.  SETTLE IT. */}
        <Reveal delayMs={60}>
          <div className="flex items-center justify-between gap-2 sm:gap-4">
            <button
              type="button"
              onClick={goPrev}
              aria-label={copy.prev_aria}
              className="editorial-pill-shadow inline-flex size-11 shrink-0 cursor-pointer items-center justify-center rounded-full border-2 border-editorial-ink bg-editorial-gold text-editorial-ink transition-all sm:size-13"
            >
              <ChevronLeft className="size-6 stroke-[2.6]" />
            </button>

            <div
              role="tablist"
              aria-label={copy.eyebrow}
              className="flex flex-1 flex-wrap items-center justify-center gap-3 sm:gap-7 md:gap-12"
            >
              {steps.map((step) => {
                const isActive = step.index === activeIndex;
                return (
                  <button
                    key={step.index}
                    type="button"
                    role="tab"
                    aria-selected={isActive}
                    onClick={() => setActiveIndex(step.index)}
                    className={`font-display-condensed relative cursor-pointer text-3xl transition-all duration-250 sm:text-5xl md:text-6xl lg:text-7xl ${
                      isActive
                        ? "scale-105 text-editorial-ink"
                        : "text-editorial-ink/24 hover:text-editorial-ink/55"
                    }`}
                  >
                    {step.word}
                    {isActive ? (
                      <span
                        aria-hidden="true"
                        className="mt-1 block h-2 w-full rounded-full bg-editorial-gold"
                      />
                    ) : null}
                  </button>
                );
              })}
            </div>

            <button
              type="button"
              onClick={goNext}
              aria-label={copy.next_aria}
              className="editorial-pill-shadow inline-flex size-11 shrink-0 cursor-pointer items-center justify-center rounded-full border-2 border-editorial-ink bg-editorial-gold text-editorial-ink transition-all sm:size-13"
            >
              <ChevronRight className="size-6 stroke-[2.6]" />
            </button>
          </div>
        </Reveal>

        {/* 3 Framed Dark-Purple Familion App UI Preview Cards */}
        <Reveal delayMs={120} className="mt-10 sm:mt-14">
          <div className="grid grid-cols-1 items-center gap-6 lg:grid-cols-12">
            {orderedSlots.map(({ step, position }) => {
              const isCenter = position === "center";
              return (
                <div
                  key={step.index}
                  onClick={() => {
                    if (!isCenter) setActiveIndex(step.index);
                  }}
                  role={isCenter ? undefined : "button"}
                  tabIndex={isCenter ? undefined : 0}
                  onKeyDown={(e) => {
                    if (!isCenter && (e.key === "Enter" || e.key === " ")) {
                      e.preventDefault();
                      setActiveIndex(step.index);
                    }
                  }}
                  className={`transition-all duration-300 ${
                    isCenter
                      ? "z-20 lg:col-span-6"
                      : position === "left"
                        ? "hidden cursor-pointer opacity-78 hover:opacity-95 lg:col-span-3 lg:block lg:-rotate-3 lg:scale-95"
                        : "hidden cursor-pointer opacity-78 hover:opacity-95 lg:col-span-3 lg:block lg:rotate-3 lg:scale-95"
                  }`}
                >
                  <div
                    className={`rounded-3xl p-5 text-editorial-paper sm:p-6 ${
                      isCenter
                        ? "editorial-card-shadow border-[3px] border-editorial-ink bg-editorial-plum ring-4 ring-editorial-gold"
                        : "border-2 border-editorial-violet bg-editorial-plum/95 shadow-xl"
                    }`}
                  >
                    {/* Card Header */}
                    <div className="flex items-center justify-between gap-2">
                      <span className="inline-flex items-center rounded-full border border-editorial-violet bg-editorial-aubergine px-3 py-1 text-[11px] font-extrabold tracking-wider text-editorial-gold uppercase">
                        {step.badge}
                      </span>
                      <span className="font-display-condensed text-lg text-editorial-paper/65">
                        {step.word}
                      </span>
                    </div>

                    {/* Hero Metric Strip Inside Preview */}
                    <div className="mt-4 rounded-2xl border border-editorial-violet/75 bg-editorial-aubergine p-4">
                      <div className="flex items-baseline justify-between gap-2">
                        <span className="text-xs font-bold text-editorial-paper/75">
                          {step.cardTitle}
                        </span>
                        <span className="text-xs font-bold text-editorial-gold tabular-nums">
                          {step.progressPct}%
                        </span>
                      </div>
                      <div className="mt-1 text-2xl font-extrabold tracking-tight text-editorial-paper tabular-nums sm:text-3xl">
                        {step.heroAmount}
                      </div>
                      <p className="mt-0.5 text-xs text-editorial-paper/65 tabular-nums">
                        {step.cardTarget}
                      </p>
                      <div className="mt-3 h-2.5 w-full overflow-hidden rounded-full bg-editorial-plum">
                        <div
                          className="h-full rounded-full bg-editorial-gold transition-all duration-500"
                          style={{ width: `${step.progressPct}%` }}
                        />
                      </div>
                    </div>

                    {/* Ledger Rows */}
                    <div className="mt-3.5 space-y-2">
                      {step.rows.map((row) => {
                        const RowIcon = row.icon;
                        return (
                          <div
                            key={row.name}
                            className="flex items-center justify-between gap-2.5 rounded-xl border border-editorial-violet/50 bg-editorial-aubergine/80 px-3 py-2.5"
                          >
                            <div className="flex min-w-0 items-center gap-2.5">
                              <span className="inline-flex size-8 shrink-0 items-center justify-center rounded-lg bg-editorial-plum text-editorial-gold">
                                <RowIcon className="size-4" />
                              </span>
                              <div className="min-w-0">
                                <p className="truncate text-xs font-bold text-editorial-paper">
                                  {row.name}
                                </p>
                                <p className="truncate text-[11px] text-editorial-paper/60">
                                  {row.meta}
                                </p>
                              </div>
                            </div>
                            <div className=" shrink-0 text-right">
                              <p className="text-xs font-extrabold text-editorial-paper tabular-nums">
                                {row.amount}
                              </p>
                              <span className="inline-flex items-center rounded-full bg-editorial-emerald/18 px-2 py-0.5 text-[10px] font-bold text-editorial-emerald">
                                {row.status}
                              </span>
                            </div>
                          </div>
                        );
                      })}
                    </div>
                  </div>
                </div>
              );
            })}
          </div>

          {/* Active Step Caption & Indicator Dots */}
          <div className="mx-auto mt-8 max-w-2xl text-center">
            <p className="text-base leading-relaxed font-semibold text-editorial-ink/82 sm:text-lg">
              {activeStep.caption}
            </p>
            <div className="mt-4 flex items-center justify-center gap-2">
              {steps.map((step) => (
                <button
                  key={step.index}
                  type="button"
                  aria-label={step.word}
                  onClick={() => setActiveIndex(step.index)}
                  className={`h-2.5 cursor-pointer rounded-full border border-editorial-ink transition-all ${
                    step.index === activeIndex
                      ? "w-9 bg-editorial-gold"
                      : "w-2.5 bg-editorial-ink/25 hover:bg-editorial-ink/50"
                  }`}
                />
              ))}
            </div>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
