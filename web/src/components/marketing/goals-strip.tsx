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
    <section className="py-12 sm:py-16">
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <Reveal className="mb-10 text-center">
          <h2 className="font-display-condensed mx-auto max-w-2xl text-3xl leading-[0.92] text-editorial-ink sm:text-5xl">
            <span className="block">{copy.headline_line1}</span>
            <span className="block">{copy.headline_line2}</span>
          </h2>
        </Reveal>

        {/* Clean Borderless Monochrome Household Flows Wall */}
        <Reveal>
          <div className="grid grid-cols-2 gap-x-4 gap-y-6 sm:grid-cols-5 sm:gap-y-8">
            {goals.map((item, idx) => {
              const Icon = item.icon;
              const isSelected = idx === selectedIndex;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setSelectedIndex(idx)}
                  aria-pressed={isSelected}
                  className={`group flex cursor-pointer items-center justify-center gap-2.5 rounded-full px-3 py-2 text-center transition-all ${
                    isSelected
                      ? "bg-editorial-ink text-editorial-paper"
                      : "text-editorial-ink/80 hover:text-editorial-ink"
                  }`}
                >
                  <Icon
                    className={`size-5 shrink-0 ${
                      isSelected ? "text-editorial-gold" : "text-editorial-ink"
                    }`}
                    strokeWidth={2.2}
                  />
                  <span className="text-sm font-extrabold tracking-tight sm:text-base">
                    {item.label}
                  </span>
                </button>
              );
            })}
          </div>

          {/* Compact Action & Receipt Preview Strip */}
          <div className="mt-8 flex flex-col items-center justify-center gap-3 text-center">
            <p className="text-xs font-semibold text-editorial-ink/75 sm:text-sm">
              <span className="font-extrabold text-editorial-ink">
                {activeGoal.label}:
              </span>{" "}
              <span className="tabular-nums">{activeGoal.preview}</span>
            </p>
            <button
              type="button"
              onClick={() => onLaunchGoalVault(activeGoal.label)}
              className="editorial-pill-shadow inline-flex cursor-pointer items-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-ink px-5 py-1.5 text-xs font-extrabold text-editorial-paper transition-colors hover:bg-editorial-plum"
            >
              {copy.use_template_cta}
              <ArrowUpRight className="size-3.5 text-editorial-gold" />
            </button>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
