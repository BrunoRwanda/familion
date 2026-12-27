"use client";

import * as React from "react";
import {
  ArrowUpRight,
  Banknote,
  Building2,
  Globe,
  GraduationCap,
  Handshake,
  HeartPulse,
  Home,
  LifeBuoy,
  Lock,
  PiggyBank,
} from "lucide-react";
import type { MarketingCopy } from "@/lib/i18n";
import { Reveal } from "./reveal";

interface GoalsStripProps {
  copy: MarketingCopy["goals"];
  onLaunchGoalVault: (goalTitle: string) => void;
}

export function GoalsStrip({ copy, onLaunchGoalVault }: GoalsStripProps) {
  const goals = React.useMemo(
    () => [
      {
        id: "rent",
        label: copy.rent_utilities,
        preview: copy.rent_utilities_preview,
        icon: Home,
      },
      {
        id: "school",
        label: copy.school_fees,
        preview: copy.school_fees_preview,
        icon: GraduationCap,
      },
      {
        id: "loans",
        label: copy.family_loans,
        preview: copy.family_loans_preview,
        icon: Handshake,
      },
      {
        id: "emergency",
        label: copy.emergency_vault,
        preview: copy.emergency_vault_preview,
        icon: LifeBuoy,
      },
      {
        id: "housing",
        label: copy.land_housing,
        preview: copy.land_housing_preview,
        icon: Building2,
      },
      {
        id: "handovers",
        label: copy.cash_handovers,
        preview: copy.cash_handovers_preview,
        icon: Banknote,
      },
      {
        id: "diaspora",
        label: copy.diaspora_transfers,
        preview: copy.diaspora_transfers_preview,
        icon: Globe,
      },
      {
        id: "medical",
        label: copy.medical_reserve,
        preview: copy.medical_reserve_preview,
        icon: HeartPulse,
      },
      {
        id: "privacy",
        label: copy.personal_privacy,
        preview: copy.personal_privacy_preview,
        icon: Lock,
      },
      {
        id: "savings",
        label: copy.group_savings,
        preview: copy.group_savings_preview,
        icon: PiggyBank,
      },
    ],
    [copy]
  );

  const [selectedIndex, setSelectedIndex] = React.useState(0);
  const activeGoal = goals[selectedIndex] ?? goals[0];

  return (
    <section className="py-14 sm:py-20">
      <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
        <Reveal className="mb-8 text-center">
          <h2 className="font-display-condensed mx-auto max-w-3xl text-3xl leading-[0.92] text-editorial-ink sm:text-5xl">
            <span className="block">{copy.headline_line1}</span>
            <span className="block">{copy.headline_line2}</span>
          </h2>
          <p className="mx-auto mt-3 max-w-xl text-sm font-medium text-editorial-ink/70 sm:text-base">
            {copy.subcopy}
          </p>
        </Reveal>

        {/* High-Contrast Monochrome Household Flows Grid */}
        <Reveal delayMs={80}>
          <div className="grid grid-cols-2 overflow-hidden rounded-3xl border-[3px] border-editorial-ink bg-editorial-paper shadow-[0_7px_0_0_var(--editorial-ink)] sm:grid-cols-5">
            {goals.map((item, idx) => {
              const Icon = item.icon;
              const isSelected = idx === selectedIndex;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setSelectedIndex(idx)}
                  aria-pressed={isSelected}
                  className={`group relative flex cursor-pointer flex-col items-center justify-center gap-2.5 border-r border-b border-editorial-ink/18 px-3 py-6 text-center transition-all sm:px-4 sm:py-7 ${
                    isSelected
                      ? "bg-editorial-ink text-editorial-paper"
                      : "bg-editorial-paper text-editorial-ink hover:bg-editorial-canvas"
                  }`}
                >
                  {isSelected ? (
                    <span className="absolute top-2.5 right-2.5 size-2.5 rounded-full bg-editorial-gold" />
                  ) : null}
                  <span
                    className={`inline-flex size-10 items-center justify-center rounded-xl border-2 transition-transform duration-200 group-hover:scale-105 ${
                      isSelected
                        ? "border-editorial-gold bg-editorial-plum text-editorial-gold"
                        : "border-editorial-ink bg-editorial-canvas text-editorial-ink"
                    }`}
                  >
                    <Icon className="size-5" />
                  </span>
                  <span className="text-xs font-extrabold tracking-tight sm:text-sm">
                    {item.label}
                  </span>
                </button>
              );
            })}
          </div>

          {/* Interactive Receipt Preview Strip for Selected Goal */}
          <div className="mt-4 flex flex-col items-center justify-between gap-3 rounded-2xl border-2 border-editorial-ink bg-editorial-aubergine px-5 py-3.5 text-editorial-paper sm:flex-row">
            <div className="flex items-center gap-3 text-center sm:text-left">
              <span className="hidden size-2.5 shrink-0 rounded-full bg-editorial-gold sm:inline-block" />
              <p className="text-xs font-semibold sm:text-sm">
                <span className="font-extrabold text-editorial-gold">
                  {activeGoal.label}:
                </span>{" "}
                <span className="tabular-nums">{activeGoal.preview}</span>
              </p>
            </div>
            <button
              type="button"
              onClick={() => onLaunchGoalVault(activeGoal.label)}
              className="inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-gold px-4 py-1.5 text-xs font-extrabold text-editorial-ink transition-transform hover:-translate-y-0.5"
            >
              {copy.use_template_cta}
              <ArrowUpRight className="size-3.5" />
            </button>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
