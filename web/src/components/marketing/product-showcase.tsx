"use client";

import * as React from "react";
import { Switch } from "@/components/ui/switch";
import type { MarketingCopy } from "@/lib/i18n";
import { Reveal } from "./reveal";

interface ProductShowcaseProps {
  copy: MarketingCopy["showcase"];
}

export function ProductShowcase({ copy }: ProductShowcaseProps) {
  const [activeTab, setActiveTab] = React.useState<0 | 1 | 2>(0);
  const [privateMode, setPrivateMode] = React.useState<boolean>(true);

  const tabs = [
    {
      index: 0 as const,
      label: copy.tab0_label,
      title: copy.tab0_title,
      desc: copy.tab0_desc,
    },
    {
      index: 1 as const,
      label: copy.tab1_label,
      title: copy.tab1_title,
      desc: copy.tab1_desc,
    },
    {
      index: 2 as const,
      label: copy.tab2_label,
      title: copy.tab2_title,
      desc: copy.tab2_desc,
    },
  ];

  const currentTab = tabs[activeTab];

  return (
    <section
      id="how-it-works"
      className="scroll-mt-20 py-20 sm:py-28 lg:py-32"
    >
      <div className="mx-auto max-w-6xl px-5 sm:px-8">
        {/* Large Clickable Typographic Tabs */}
        <Reveal>
          <div
            role="tablist"
            aria-label="Familion Workflow"
            className="flex flex-wrap items-baseline gap-6 border-b border-editorial-plum/12 pb-6 sm:gap-12"
          >
            {tabs.map((tab) => {
              const isActive = tab.index === activeTab;
              return (
                <button
                  key={tab.index}
                  type="button"
                  role="tab"
                  aria-selected={isActive}
                  onClick={() => setActiveTab(tab.index)}
                  className={`font-display-condensed relative cursor-pointer pb-2 text-4xl transition-colors duration-200 sm:text-6xl ${
                    isActive
                      ? "text-editorial-ink"
                      : "text-editorial-ink/25 hover:text-editorial-ink/55"
                  }`}
                >
                  {tab.label}
                  {isActive ? (
                    <span
                      aria-hidden="true"
                      className="absolute inset-x-0 bottom-0 h-1 bg-editorial-gold"
                    />
                  ) : null}
                </button>
              );
            })}
          </div>
        </Reveal>

        {/* Interactive Dark-Purple App Screen + Concise 2-Sentence Explanation */}
        <Reveal
          delayMs={80}
          className="mt-12 grid grid-cols-1 items-center gap-10 lg:grid-cols-12 lg:gap-14"
        >
          {/* Left: Interactive App Screen */}
          <div className="lg:col-span-7">
            <div className="editorial-hairline-dark rounded-3xl bg-editorial-aubergine p-6 text-editorial-paper transition-all duration-300 sm:p-8">
              {activeTab === 0 ? (
                <div>
                  <div className="flex items-baseline justify-between gap-4">
                    <h3 className="text-base font-bold text-editorial-paper">
                      {copy.tab0_card_title}
                    </h3>
                    <span className="text-xs font-semibold text-editorial-gold tabular-nums">
                      {copy.tab0_card_meta}
                    </span>
                  </div>

                  <div className="mt-4 h-2 w-full overflow-hidden rounded-full bg-editorial-plum">
                    <div className="h-full w-[82%] rounded-full bg-editorial-gold" />
                  </div>

                  <div className="mt-6 space-y-3">
                    {[
                      {
                        name: copy.tab0_row1_name,
                        role: copy.tab0_row1_role,
                        amount: copy.tab0_row1_amount,
                      },
                      {
                        name: copy.tab0_row2_name,
                        role: copy.tab0_row2_role,
                        amount: copy.tab0_row2_amount,
                      },
                      {
                        name: copy.tab0_row3_name,
                        role: copy.tab0_row3_role,
                        amount: copy.tab0_row3_amount,
                      },
                    ].map((row) => (
                      <div
                        key={row.name}
                        className="editorial-hairline-dark flex items-center justify-between rounded-2xl bg-editorial-plum/85 px-4 py-3.5"
                      >
                        <div>
                          <p className="text-sm font-semibold text-editorial-paper">
                            {row.name}
                          </p>
                          <p className="text-xs text-editorial-paper/60">
                            {row.role}
                          </p>
                        </div>
                        <span className="text-sm font-bold text-editorial-paper tabular-nums">
                          {row.amount}
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              ) : null}

              {activeTab === 1 ? (
                <div>
                  <div className="flex items-baseline justify-between gap-4">
                    <h3 className="text-base font-bold text-editorial-paper">
                      {copy.tab1_card_title}
                    </h3>
                    <span className="text-xs font-semibold text-editorial-paper/65">
                      {copy.tab1_card_meta}
                    </span>
                  </div>

                  <div className="editorial-hairline-dark mt-5 flex items-center justify-between gap-4 rounded-2xl bg-editorial-plum p-4">
                    <div>
                      <p className="text-sm font-bold text-editorial-paper">
                        {copy.tab1_toggle_label}
                      </p>
                      <p className="mt-0.5 text-xs text-editorial-paper/65">
                        {privateMode ? copy.tab1_toggle_on : copy.tab1_toggle_off}
                      </p>
                    </div>
                    <Switch
                      checked={privateMode}
                      onCheckedChange={setPrivateMode}
                      aria-label={copy.tab1_toggle_label}
                      className="data-checked:bg-editorial-gold"
                    />
                  </div>

                  <div className="mt-4 space-y-3">
                    {[
                      {
                        name: copy.tab1_row1_name,
                        meta: copy.tab1_row1_meta,
                        amount: copy.tab1_row1_amount,
                      },
                      {
                        name: copy.tab1_row2_name,
                        meta: copy.tab1_row2_meta,
                        amount: copy.tab1_row2_amount,
                      },
                    ].map((row) => (
                      <div
                        key={row.name}
                        className="editorial-hairline-dark flex items-center justify-between rounded-2xl bg-editorial-plum/85 px-4 py-3.5"
                      >
                        <div>
                          <p className="text-sm font-semibold text-editorial-paper">
                            {row.name}
                          </p>
                          <p className="text-xs text-editorial-paper/60">
                            {row.meta}
                          </p>
                        </div>
                        <span className="text-sm font-bold text-editorial-paper tabular-nums">
                          {row.amount}
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              ) : null}

              {activeTab === 2 ? (
                <div>
                  <div className="flex items-baseline justify-between gap-4">
                    <h3 className="text-base font-bold text-editorial-paper">
                      {copy.tab2_card_title}
                    </h3>
                    <span className="text-xs font-semibold text-editorial-paper/65">
                      {copy.tab2_card_meta}
                    </span>
                  </div>

                  <div className="mt-5 space-y-3">
                    {[
                      {
                        name: copy.tab2_row1_name,
                        meta: copy.tab2_row1_meta,
                        amount: copy.tab2_row1_amount,
                        overdue: false,
                      },
                      {
                        name: copy.tab2_row2_name,
                        meta: copy.tab2_row2_meta,
                        amount: copy.tab2_row2_amount,
                        overdue: false,
                      },
                      {
                        name: copy.tab2_row3_name,
                        meta: copy.tab2_row3_meta,
                        amount: copy.tab2_row3_amount,
                        overdue: true,
                      },
                    ].map((row) => (
                      <div
                        key={row.name}
                        className="editorial-hairline-dark flex items-center justify-between gap-3 rounded-2xl bg-editorial-plum/85 px-4 py-3.5"
                      >
                        <div className="min-w-0">
                          <p className="truncate text-sm font-semibold text-editorial-paper">
                            {row.name}
                          </p>
                          <p className="truncate text-xs text-editorial-paper/60 tabular-nums">
                            {row.meta}
                          </p>
                        </div>
                        <div className="shrink-0 text-right">
                          <p className="text-sm font-bold text-editorial-paper tabular-nums">
                            {row.amount}
                          </p>
                          <span
                            className={`text-xs font-bold ${
                              row.overdue
                                ? "text-editorial-coral"
                                : "text-editorial-emerald"
                            }`}
                          >
                            {row.overdue
                              ? copy.status_overdue
                              : copy.status_confirmed}
                          </span>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              ) : null}
            </div>
          </div>

          {/* Right: Concise 2-Sentence Explanation */}
          <div className="space-y-4 lg:col-span-5">
            <h2 className="text-2xl leading-tight font-bold tracking-tight text-editorial-ink sm:text-3xl">
              {currentTab.title}
            </h2>
            <p className="text-base leading-relaxed font-medium text-editorial-ink/75">
              {currentTab.desc}
            </p>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
