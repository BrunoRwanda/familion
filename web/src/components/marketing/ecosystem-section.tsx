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
    <section className="py-16 sm:py-20">
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        {/* Centered Headline Flanked by Two Small Purple/Gold Illustrations */}
        <Reveal className="flex flex-col items-center justify-center gap-4 text-center md:flex-row md:gap-7">
          <EcosystemTokenIllustration variant="left" />
          <div>
            <h2 className="font-display-condensed text-4xl leading-[0.9] text-editorial-ink sm:text-6xl">
              <span className="block">{copy.headline_line1}</span>
              <span className="block">{copy.headline_line2}</span>
            </h2>
            <p className="mx-auto mt-3 max-w-lg text-sm font-semibold text-editorial-ink/72 sm:text-base">
              {copy.subcopy}
            </p>
          </div>
          <EcosystemTokenIllustration variant="right" />
        </Reveal>

        {/* Open Isometric-Style Radial Hub Graphic on Canvas */}
        <Reveal className="mt-10 sm:mt-12">
          <div className="relative mx-auto flex max-w-4xl flex-col items-center gap-6 py-4">
            {/* Central Familion Core */}
            <div className="flex flex-col items-center gap-2">
              <div className="flex size-20 items-center justify-center rounded-full border-[3px] border-editorial-ink bg-editorial-plum shadow-[0_6px_0_0_var(--editorial-ink)] ring-4 ring-editorial-gold">
                <LionCrestMark size={48} />
              </div>
              <span className="font-display-condensed rounded-full border-2 border-editorial-ink bg-editorial-gold px-4 py-0.5 text-xs tracking-wide text-editorial-ink">
                {copy.hub_center_label}
              </span>
            </div>

            {/* 5 Floating Channel Tiles */}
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
                        ? "border-editorial-ink bg-editorial-plum text-editorial-paper shadow-[0_5px_0_0_var(--editorial-ink)]"
                        : "border-editorial-ink/25 bg-editorial-paper text-editorial-ink hover:border-editorial-ink"
                    }`}
                  >
                    <Icon
                      className={`size-5 ${
                        isActive ? "text-editorial-gold" : "text-editorial-plum"
                      }`}
                    />
                    <span className="text-xs font-extrabold tracking-tight sm:text-sm">
                      {ch.label}
                    </span>
                  </button>
                );
              })}
            </div>

            <p className="max-w-xl text-center text-xs font-semibold text-editorial-ink/78 sm:text-sm">
              <span className="font-extrabold text-editorial-plum">
                {activeChannel.label}:
              </span>{" "}
              {activeChannel.detail}
            </p>
          </div>
        </Reveal>

        {/* Two Clean Side-by-Side Mini Callout Columns Below */}
        <Reveal className="mx-auto mt-10 grid max-w-4xl grid-cols-1 gap-8 border-t border-editorial-ink/12 pt-10 md:grid-cols-2">
          <div className="space-y-3">
            <h3 className="text-lg font-extrabold text-editorial-ink">
              {copy.admin_title}
            </h3>
            <p className="text-sm leading-relaxed font-medium text-editorial-ink/75">
              {copy.admin_body}
            </p>
            <button
              type="button"
              onClick={() => onOpenQuickStart("family")}
              className="editorial-pill-shadow inline-flex h-10 cursor-pointer items-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-gold px-5 text-xs font-extrabold text-editorial-ink transition-all"
            >
              {copy.admin_cta}
              <ArrowRight className="size-3.5" />
            </button>
          </div>

          <div className="space-y-3">
            <h3 className="text-lg font-extrabold text-editorial-ink">
              {copy.member_title}
            </h3>
            <p className="text-sm leading-relaxed font-medium text-editorial-ink/75">
              {copy.member_body}
            </p>
            <button
              type="button"
              onClick={() => onOpenQuickStart("personal")}
              className="editorial-pill-shadow inline-flex h-10 cursor-pointer items-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-plum px-5 text-xs font-extrabold text-editorial-paper transition-all hover:bg-editorial-aubergine"
            >
              {copy.member_cta}
              <ArrowRight className="size-3.5" />
            </button>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
