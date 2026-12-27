"use client";

import * as React from "react";
import {
  ArrowRight,
  Banknote,
  Building2,
  CalendarSync,
  Smartphone,
  WifiOff,
} from "lucide-react";
import type { MarketingCopy } from "@/lib/i18n";
import type { QuickStartIntent } from "./quick-start-modal";
import { LionCrestMark } from "./brand-logo";
import { EcosystemTokenIllustration } from "./illustrations/section-illustrations";
import { Reveal } from "./reveal";

interface EcosystemSectionProps {
  copy: MarketingCopy["ecosystem"];
  onOpenQuickStart: (intent: QuickStartIntent) => void;
}

export function EcosystemSection({
  copy,
  onOpenQuickStart,
}: EcosystemSectionProps) {
  const channels = React.useMemo(
    () => [
      {
        id: "cash",
        label: copy.ch_cash,
        detail: copy.ch_cash_detail,
        icon: Banknote,
      },
      {
        id: "momo",
        label: copy.ch_momo,
        detail: copy.ch_momo_detail,
        icon: Smartphone,
      },
      {
        id: "bank",
        label: copy.ch_bank,
        detail: copy.ch_bank_detail,
        icon: Building2,
      },
      {
        id: "offline",
        label: copy.ch_offline,
        detail: copy.ch_offline_detail,
        icon: WifiOff,
      },
      {
        id: "recurring",
        label: copy.ch_recurring,
        detail: copy.ch_recurring_detail,
        icon: CalendarSync,
      },
    ],
    [copy]
  );

  const [activeChannelId, setActiveChannelId] = React.useState<string>("momo");
  const activeChannel =
    channels.find((c) => c.id === activeChannelId) ?? channels[0];

  return (
    <section className="py-16 sm:py-24">
      <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
        {/* Centered Headline Flanked by Two Small Purple/Gold Illustrations */}
        <Reveal className="flex flex-col items-center justify-center gap-5 text-center md:flex-row md:gap-8">
          <EcosystemTokenIllustration variant="left" />
          <div>
            <h2 className="font-display-condensed text-4xl leading-[0.9] text-editorial-ink sm:text-6xl">
              <span className="block">{copy.headline_line1}</span>
              <span className="block">{copy.headline_line2}</span>
            </h2>
            <p className="mx-auto mt-3 max-w-xl text-sm font-semibold text-editorial-ink/72 sm:text-base">
              {copy.subcopy}
            </p>
          </div>
          <EcosystemTokenIllustration variant="right" />
        </Reveal>

        {/* Central Visual Hub Graphic */}
        <Reveal delayMs={90} className="mt-10 sm:mt-12">
          <div className="editorial-card-shadow relative overflow-hidden rounded-3xl border-[3px] border-editorial-ink bg-editorial-plum p-6 text-editorial-paper sm:p-10">
            {/* Decorative Radial Spokes Background */}
            <svg
              aria-hidden="true"
              viewBox="0 0 800 220"
              className="pointer-events-none absolute inset-0 h-full w-full opacity-30"
              preserveAspectRatio="none"
            >
              <line
                x1="80"
                y1="40"
                x2="400"
                y2="110"
                stroke="var(--editorial-gold)"
                strokeWidth="2.5"
                strokeDasharray="6 6"
              />
              <line
                x1="240"
                y1="30"
                x2="400"
                y2="110"
                stroke="var(--editorial-gold)"
                strokeWidth="2.5"
                strokeDasharray="6 6"
              />
              <line
                x1="560"
                y1="30"
                x2="400"
                y2="110"
                stroke="var(--editorial-gold)"
                strokeWidth="2.5"
                strokeDasharray="6 6"
              />
              <line
                x1="720"
                y1="40"
                x2="400"
                y2="110"
                stroke="var(--editorial-gold)"
                strokeWidth="2.5"
                strokeDasharray="6 6"
              />
              <line
                x1="400"
                y1="195"
                x2="400"
                y2="110"
                stroke="var(--editorial-gold)"
                strokeWidth="2.5"
                strokeDasharray="6 6"
              />
            </svg>

            <div className="relative z-10 flex flex-col items-center gap-6">
              {/* Central Familion Vault Core */}
              <div className="flex flex-col items-center gap-2">
                <div className="flex size-20 items-center justify-center rounded-3xl border-[3px] border-editorial-ink bg-editorial-aubergine ring-4 ring-editorial-gold">
                  <LionCrestMark size={52} />
                </div>
                <span className="font-display-condensed rounded-full bg-editorial-gold px-4 py-0.5 text-sm tracking-wide text-editorial-ink">
                  {copy.hub_center_label}
                </span>
              </div>

              {/* 5 Interactive Money Channel Nodes */}
              <div className="grid w-full grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
                {channels.map((ch) => {
                  const Icon = ch.icon;
                  const isActive = ch.id === activeChannel.id;
                  return (
                    <button
                      key={ch.id}
                      type="button"
                      onClick={() => setActiveChannelId(ch.id)}
                      aria-pressed={isActive}
                      className={`flex cursor-pointer flex-col items-center justify-center gap-2 rounded-2xl border-2 px-3 py-4 text-center transition-all ${
                        isActive
                          ? "border-editorial-ink bg-editorial-gold text-editorial-ink shadow-[0_4px_0_0_var(--editorial-ink)]"
                          : "border-editorial-violet bg-editorial-aubergine/90 text-editorial-paper hover:border-editorial-gold/70"
                      }`}
                    >
                      <Icon
                        className={`size-5 ${
                          isActive ? "text-editorial-ink" : "text-editorial-gold"
                        }`}
                      />
                      <span className="text-xs font-extrabold tracking-tight sm:text-sm">
                        {ch.label}
                      </span>
                    </button>
                  );
                })}
              </div>

              {/* Active Channel Readout */}
              <div className="w-full max-w-2xl rounded-2xl border border-editorial-violet bg-editorial-aubergine px-5 py-3 text-center text-xs font-semibold text-editorial-paper/90 sm:text-sm">
                <span className="font-extrabold text-editorial-gold">
                  {activeChannel.label}:
                </span>{" "}
                {activeChannel.detail}
              </div>
            </div>
          </div>
        </Reveal>

        {/* Two Side-by-Side Mini Callout Columns Below */}
        <Reveal delayMs={140} className="mt-8 grid grid-cols-1 gap-6 md:grid-cols-2">
          {/* For Household Admins (Gold Pill Button) */}
          <div className="flex flex-col justify-between gap-5 rounded-3xl border-[3px] border-editorial-ink bg-editorial-paper p-6 shadow-[0_6px_0_0_var(--editorial-ink)] sm:p-8">
            <div className="space-y-2">
              <h3 className="font-display-condensed text-2xl text-editorial-ink sm:text-3xl">
                {copy.admin_title}
              </h3>
              <p className="text-sm leading-relaxed font-medium text-editorial-ink/78 sm:text-base">
                {copy.admin_body}
              </p>
            </div>
            <div>
              <button
                type="button"
                onClick={() => onOpenQuickStart("family")}
                className="editorial-pill-shadow inline-flex h-11 cursor-pointer items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-gold px-6 text-sm font-extrabold text-editorial-ink transition-all"
              >
                {copy.admin_cta}
                <ArrowRight className="size-4" />
              </button>
            </div>
          </div>

          {/* For Individual Members (Purple Pill Button) */}
          <div className="flex flex-col justify-between gap-5 rounded-3xl border-[3px] border-editorial-ink bg-editorial-paper p-6 shadow-[0_6px_0_0_var(--editorial-ink)] sm:p-8">
            <div className="space-y-2">
              <h3 className="font-display-condensed text-2xl text-editorial-ink sm:text-3xl">
                {copy.member_title}
              </h3>
              <p className="text-sm leading-relaxed font-medium text-editorial-ink/78 sm:text-base">
                {copy.member_body}
              </p>
            </div>
            <div>
              <button
                type="button"
                onClick={() => onOpenQuickStart("personal")}
                className="editorial-pill-shadow inline-flex h-11 cursor-pointer items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-plum px-6 text-sm font-extrabold text-editorial-paper transition-all hover:bg-editorial-aubergine"
              >
                {copy.member_cta}
                <ArrowRight className="size-4" />
              </button>
            </div>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
