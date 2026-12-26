"use client";

import React, { useCallback, useEffect, useRef, useState } from "react";
import Link from "next/link";
import {
  ArrowDown,
  ArrowLeftRight,
  Banknote,
  BookOpen,
  Building2,
  Coins,
  Download,
  Globe,
  Lock,
  Play,
  RotateCw,
  ShieldCheck,
  ShoppingBag,
  Smartphone,
  Sparkles,
  Users,
  Wallet,
} from "lucide-react";
import { t, type Locale } from "@/lib/i18n";
import { Familion3DStage } from "@/components/three/Familion3DStage";
import type { StageHudSnapshot } from "@/components/three/Familion3DCanvas";
import type { ShowcaseSelection } from "@/components/three/currencyInspector";
import { formatRwf, type LandingActIndex } from "@/components/three/scrollTimeline";
import { cn } from "@/lib/utils";

interface LandingStoryProps {
  locale: Locale;
}

const ACT_IDS = ["hero", "custody", "handovers", "scopes", "grow"] as const;
const SHOWCASE_OPTIONS: Array<{ id: ShowcaseSelection; label?: string }> = [
  { id: "bag" },
  { id: 5000, label: "5,000" },
  { id: 2000, label: "2,000" },
  { id: 1000, label: "1,000" },
  { id: 500, label: "500" },
  { id: 100, label: "100" },
];

export function LandingStory({ locale }: LandingStoryProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const scrollProgressRef = useRef<number>(0);

  const [showcaseSelection, setShowcaseSelection] = useState<ShowcaseSelection>("bag");
  const [flipCount, setFlipCount] = useState<number>(0);
  const [hud, setHud] = useState<StageHudSnapshot>({
    actIndex: 0,
    bagBalanceRwf: 2_500_000,
    activeFlowRwf: 0,
    progress: 0,
  });

  useEffect(() => {
    const updateScroll = () => {
      const container = containerRef.current;
      if (!container) return;
      const rect = container.getBoundingClientRect();
      const scrollable = Math.max(1, container.offsetHeight - window.innerHeight);
      const raw = -rect.top / scrollable;
      scrollProgressRef.current = Math.min(1, Math.max(0, raw));
    };

    updateScroll();
    window.addEventListener("scroll", updateScroll, { passive: true });
    window.addEventListener("resize", updateScroll, { passive: true });
    return () => {
      window.removeEventListener("scroll", updateScroll);
      window.removeEventListener("resize", updateScroll);
    };
  }, []);

  const handleHudChange = useCallback((snapshot: StageHudSnapshot) => {
    setHud(snapshot);
  }, []);

  const handleSelectShowcase = useCallback((next: ShowcaseSelection) => {
    setShowcaseSelection(next);
  }, []);

  const handleFlip = useCallback(() => {
    setFlipCount((prev) => prev + 1);
  }, []);

  const scrollToAct = useCallback((actIndex: LandingActIndex) => {
    setShowcaseSelection("bag");
    const el = document.getElementById(`landing-act-${ACT_IDS[actIndex]}`);
    el?.scrollIntoView({ behavior: "smooth", block: "start" });
  }, []);

  const otherLocale: Locale = locale === "rw" ? "en" : "rw";
  const actBadgeKeys = [
    "landing_3d.act1_badge",
    "landing_3d.act2_badge",
    "landing_3d.act3_badge",
    "landing_3d.act4_badge",
    "landing_3d.act5_badge",
  ] as const;

  return (
    <div ref={containerRef} className="relative w-full overflow-x-clip">
      {/* Persistent Full-Viewport 3D Rwandan Francs Bag & Currency Stage */}
      <Familion3DStage
        scrollProgressRef={scrollProgressRef}
        showcaseSelection={showcaseSelection}
        flipCount={flipCount}
        onHudChange={handleHudChange}
      />

      {/* Floating Round Live RWF Bag Balance HUD */}
      <div className="pointer-events-none fixed bottom-5 left-4 z-30 sm:bottom-7 sm:left-7">
        <div className="pointer-events-auto inline-flex items-center gap-3 rounded-full border border-primary/25 bg-background/80 px-4 py-2.5 shadow-[0_12px_40px_rgba(11,9,10,0.16)] backdrop-blur-xl dark:bg-[#161a1d]/85">
          <span className="relative flex size-2.5">
            <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-[#ffc607] opacity-75" />
            <span className="relative inline-flex size-2.5 rounded-full bg-[#634f96]" />
          </span>
          <div className="flex flex-col leading-none">
            <span className="text-[10px] font-bold uppercase tracking-[0.18em] text-muted-foreground">
              {t(locale, "landing_3d.hud_bag_label")}
            </span>
            <span className="font-archivo text-sm font-black tabular-nums text-foreground sm:text-base">
              {formatRwf(hud.bagBalanceRwf)}
            </span>
          </div>
          {hud.activeFlowRwf > 0 && (
            <span className="hidden rounded-full bg-primary/12 px-2.5 py-1 text-[11px] font-bold tabular-nums text-primary sm:inline-flex">
              {formatRwf(hud.activeFlowRwf)}
            </span>
          )}
        </div>
      </div>

      {/* Floating 3D Currency & Money Bag Front/Back Inspector Pill Bar */}
      <div
        role="toolbar"
        aria-label={t(locale, "landing_3d.showcase_label")}
        className="pointer-events-none fixed bottom-5 right-4 z-30 sm:bottom-7 sm:right-7"
      >
        <div className="pointer-events-auto inline-flex items-center gap-1 rounded-full border border-primary/25 bg-background/82 p-1.5 shadow-[0_12px_40px_rgba(11,9,10,0.16)] backdrop-blur-xl dark:bg-[#161a1d]/88">
          {SHOWCASE_OPTIONS.map((opt) => {
            const active = showcaseSelection === opt.id;
            return (
              <button
                key={String(opt.id)}
                type="button"
                onClick={() => handleSelectShowcase(opt.id)}
                aria-pressed={active}
                className={cn(
                  "inline-flex items-center gap-1 rounded-full px-2.5 py-1.5 text-[11px] font-bold tabular-nums transition sm:px-3 sm:text-xs",
                  active
                    ? "bg-[#634f96] text-white shadow-[0_6px_18px_rgba(99,79,150,0.38)]"
                    : "text-foreground/75 hover:bg-primary/10 hover:text-primary",
                )}
              >
                {opt.id === "bag" ? (
                  <>
                    <ShoppingBag className="size-3.5" />
                    <span className="hidden sm:inline">{t(locale, "landing_3d.showcase_bag")}</span>
                  </>
                ) : opt.id === 100 ? (
                  <>
                    <Coins className="size-3.5" />
                    <span>{opt.label}</span>
                  </>
                ) : (
                  <span>{opt.label}</span>
                )}
              </button>
            );
          })}
          <button
            type="button"
            onClick={handleFlip}
            title={t(locale, "landing_3d.showcase_flip")}
            aria-label={t(locale, "landing_3d.showcase_flip")}
            className="ml-0.5 inline-flex size-8 items-center justify-center rounded-full border border-border/80 bg-background/75 text-foreground/80 transition hover:border-primary/40 hover:text-primary"
          >
            <RotateCw className="size-3.5" />
          </button>
        </div>
      </div>

      {/* Right-Edge Circular 5-Act Scroll Navigator */}
      <nav
        aria-label={t(locale, "landing_3d.nav_label")}
        className="fixed right-4 top-1/2 z-30 hidden -translate-y-1/2 flex-col items-end gap-3 md:flex sm:right-7"
      >
        {ACT_IDS.map((id, idx) => {
          const actIdx = idx as LandingActIndex;
          const active = hud.actIndex === actIdx;
          return (
            <button
              key={id}
              type="button"
              onClick={() => scrollToAct(actIdx)}
              aria-label={t(locale, actBadgeKeys[actIdx])}
              className="group flex items-center gap-2.5 focus:outline-none"
            >
              <span
                className={cn(
                  "rounded-full bg-background/85 px-2.5 py-1 text-[11px] font-semibold backdrop-blur-md transition-all",
                  active
                    ? "translate-x-0 opacity-100 text-primary border border-primary/25"
                    : "translate-x-2 opacity-0 group-hover:translate-x-0 group-hover:opacity-100 text-muted-foreground",
                )}
              >
                {t(locale, actBadgeKeys[actIdx])}
              </span>
              <span
                className={cn(
                  "block rounded-full transition-all duration-300",
                  active
                    ? "h-8 w-2.5 bg-[#634f96] shadow-[0_0_16px_rgba(255,198,7,0.7)]"
                    : "size-2.5 bg-foreground/25 group-hover:bg-[#ffc607]/70",
                )}
              />
            </button>
          );
        })}
      </nav>

      {/* Foreground Ultra-Minimal 5-Act Sections */}
      <div className="relative z-10 mx-auto max-w-6xl px-5 sm:px-8">
        {/* ACT 1 — HERO: Packed Woven Burlap Bag of Real Rwandan Francs */}
        <section
          id="landing-act-hero"
          className="flex min-h-[92vh] flex-col justify-end pb-24 pt-12 md:justify-center md:pb-12"
        >
          <div className="max-w-lg space-y-6">
            <div className="flex flex-wrap items-center gap-2">
              <span className="inline-flex items-center gap-2 rounded-full border border-primary/30 bg-background/80 px-3.5 py-1.5 text-xs font-bold text-primary backdrop-blur-md">
                <Sparkles className="size-3.5" />
                <span>{t(locale, "landing_3d.act1_badge")}</span>
              </span>
              <Link
                href={`/${otherLocale}`}
                className="inline-flex items-center gap-1.5 rounded-full border border-border bg-background/75 px-3 py-1.5 text-xs font-bold text-foreground/80 backdrop-blur-md transition hover:border-primary/40 hover:text-primary"
              >
                <Globe className="size-3.5 text-primary" />
                <span>{otherLocale.toUpperCase()}</span>
              </Link>
            </div>

            <h1 className="font-archivo text-5xl font-black leading-[0.98] tracking-tight text-foreground sm:text-7xl">
              {t(locale, "landing_3d.act1_title")}
            </h1>

            <p className="max-w-sm text-base font-medium text-foreground/75 sm:text-lg">
              {t(locale, "landing_3d.act1_sub")}
            </p>

            <div className="flex flex-wrap items-center gap-3 pt-1">
              <Link
                href="/app"
                className="inline-flex items-center gap-2.5 rounded-full bg-[#634f96] px-6 py-3.5 text-sm font-bold text-white shadow-[0_14px_34px_rgba(99,79,150,0.38)] transition hover:-translate-y-0.5 hover:bg-[#7862b0]"
              >
                <Play className="size-4 fill-current" />
                <span>{t(locale, "landing_3d.cta_open_app")}</span>
              </Link>
              <Link
                href={`/${locale}/report/demo`}
                className="inline-flex items-center gap-2 rounded-full border border-border bg-background/80 px-5 py-3.5 text-sm font-bold text-foreground backdrop-blur-md transition hover:border-primary/40 hover:text-primary"
              >
                <ShieldCheck className="size-4 text-primary" />
                <span>{t(locale, "landing_3d.cta_mother_report")}</span>
              </Link>
            </div>

            <button
              type="button"
              onClick={() => scrollToAct(1)}
              className="inline-flex items-center gap-2 pt-4 text-xs font-bold uppercase tracking-[0.2em] text-muted-foreground transition hover:text-primary"
            >
              <span>{t(locale, "landing_3d.scroll_cue")}</span>
              <ArrowDown className="size-3.5 animate-bounce text-primary" />
            </button>
          </div>
        </section>

        {/* ACT 2 — CUSTODY WALLETS: RWF Leaves Bag into 3 Round Pods */}
        <section
          id="landing-act-custody"
          className="flex min-h-[88vh] flex-col justify-end pb-20 md:items-start md:justify-center md:pb-0"
        >
          <div className="max-w-md rounded-[2rem] border border-primary/20 bg-background/72 p-7 shadow-[0_18px_60px_rgba(11,9,10,0.12)] backdrop-blur-xl dark:bg-[#161a1d]/75">
            <span className="inline-flex items-center gap-2 rounded-full bg-primary/12 px-3 py-1 text-xs font-bold text-primary">
              <Wallet className="size-3.5" />
              <span>{t(locale, "landing_3d.act2_badge")}</span>
            </span>

            <h2 className="mt-4 font-archivo text-3xl font-black tracking-tight text-foreground sm:text-5xl">
              {t(locale, "landing_3d.act2_title")}
            </h2>

            <p className="mt-2.5 text-sm font-medium text-foreground/75 sm:text-base">
              {t(locale, "landing_3d.act2_sub")}
            </p>

            <div className="mt-5 flex flex-wrap gap-2">
              <span className="inline-flex items-center gap-1.5 rounded-full border border-border bg-background/85 px-3 py-1.5 text-xs font-bold">
                <Banknote className="size-3.5 text-[#634f96] dark:text-[#ffc607]" />
                <span>{t(locale, "landing_3d.pill_cash")}</span>
              </span>
              <span className="inline-flex items-center gap-1.5 rounded-full border border-border bg-background/85 px-3 py-1.5 text-xs font-bold">
                <Smartphone className="size-3.5 text-[#e76f51]" />
                <span>{t(locale, "landing_3d.pill_momo")}</span>
              </span>
              <span className="inline-flex items-center gap-1.5 rounded-full border border-border bg-background/85 px-3 py-1.5 text-xs font-bold">
                <Building2 className="size-3.5 text-[#2a9d8f]" />
                <span>{t(locale, "landing_3d.pill_bank")}</span>
              </span>
            </div>
          </div>
        </section>

        {/* ACT 3 — HANDOVERS & SPEND: Interactive Real 3D Denominations */}
        <section
          id="landing-act-handovers"
          className="flex min-h-[88vh] flex-col justify-end pb-20 md:items-end md:justify-center md:pb-0"
        >
          <div className="max-w-md rounded-[2rem] border border-primary/20 bg-background/72 p-7 shadow-[0_18px_60px_rgba(11,9,10,0.12)] backdrop-blur-xl dark:bg-[#161a1d]/75">
            <span className="inline-flex items-center gap-2 rounded-full bg-primary/12 px-3 py-1 text-xs font-bold text-primary">
              <ArrowLeftRight className="size-3.5" />
              <span>{t(locale, "landing_3d.act3_badge")}</span>
            </span>

            <h2 className="mt-4 font-archivo text-3xl font-black tracking-tight text-foreground sm:text-5xl">
              {t(locale, "landing_3d.act3_title")}
            </h2>

            <p className="mt-2.5 text-sm font-medium text-foreground/75 sm:text-base">
              {t(locale, "landing_3d.act3_sub")}
            </p>

            <div className="mt-5 flex flex-wrap gap-2">
              {([5000, 2000, 1000, 500, 100] as const).map((denom) => {
                const selected = showcaseSelection === denom;
                return (
                  <button
                    key={denom}
                    type="button"
                    onClick={() => handleSelectShowcase(selected ? "bag" : denom)}
                    className={cn(
                      "rounded-full px-3 py-1 text-xs font-bold transition",
                      selected
                        ? "bg-[#634f96] text-white"
                        : "bg-foreground/8 text-foreground/85 hover:bg-primary/15 hover:text-primary",
                    )}
                  >
                    {denom.toLocaleString("en-US")} FRW
                  </button>
                );
              })}
            </div>
          </div>
        </section>

        {/* ACT 4 — DUAL SCOPES: Personal Shield + Family Vault */}
        <section
          id="landing-act-scopes"
          className="flex min-h-[88vh] flex-col justify-end pb-20 md:items-start md:justify-center md:pb-0"
        >
          <div className="max-w-md rounded-[2rem] border border-primary/20 bg-background/72 p-7 shadow-[0_18px_60px_rgba(11,9,10,0.12)] backdrop-blur-xl dark:bg-[#161a1d]/75">
            <span className="inline-flex items-center gap-2 rounded-full bg-primary/12 px-3 py-1 text-xs font-bold text-primary">
              <Lock className="size-3.5" />
              <span>{t(locale, "landing_3d.act4_badge")}</span>
            </span>

            <h2 className="mt-4 font-archivo text-3xl font-black tracking-tight text-foreground sm:text-5xl">
              {t(locale, "landing_3d.act4_title")}
            </h2>

            <p className="mt-2.5 text-sm font-medium text-foreground/75 sm:text-base">
              {t(locale, "landing_3d.act4_sub")}
            </p>

            <div className="mt-5 flex items-center gap-2">
              <span className="inline-flex items-center gap-1.5 rounded-full border border-primary/30 bg-primary/10 px-3.5 py-1.5 text-xs font-bold text-primary">
                <Lock className="size-3.5" />
                <span>{t(locale, "landing_3d.pill_personal")}</span>
              </span>
              <span className="inline-flex items-center gap-1.5 rounded-full border border-border bg-background/85 px-3.5 py-1.5 text-xs font-bold text-foreground">
                <Users className="size-3.5 text-primary" />
                <span>{t(locale, "landing_3d.pill_family")}</span>
              </span>
            </div>
          </div>
        </section>

        {/* ACT 5 — FINALE: RWF Surges Back & Grows BIG in the Burlap Bag */}
        <section
          id="landing-act-grow"
          className="flex min-h-[96vh] flex-col items-center justify-end pb-24 text-center md:pb-20"
        >
          <div className="max-w-xl rounded-[2.5rem] border border-primary/25 bg-background/78 px-7 py-8 shadow-[0_24px_80px_rgba(99,79,150,0.18)] backdrop-blur-xl dark:bg-[#161a1d]/82">
            <span className="inline-flex items-center gap-2 rounded-full bg-[#634f96] px-4 py-1.5 text-xs font-bold text-white">
              <ShieldCheck className="size-3.5" />
              <span>{t(locale, "landing_3d.act5_badge")}</span>
            </span>

            <h2 className="mt-4 font-archivo text-4xl font-black tracking-tight text-foreground sm:text-6xl">
              {t(locale, "landing_3d.act5_title")}
            </h2>

            <p className="mx-auto mt-2.5 max-w-md text-sm font-medium text-foreground/75 sm:text-base">
              {t(locale, "landing_3d.act5_sub")}
            </p>

            <div className="mt-6 flex flex-wrap items-center justify-center gap-3">
              <Link
                href="/app"
                className="inline-flex items-center gap-2 rounded-full bg-[#634f96] px-6 py-3.5 text-sm font-bold text-white shadow-[0_14px_34px_rgba(99,79,150,0.38)] transition hover:-translate-y-0.5 hover:bg-[#7862b0]"
              >
                <Play className="size-4 fill-current" />
                <span>{t(locale, "landing_3d.cta_open_app")}</span>
              </Link>
              <Link
                href="/download"
                className="inline-flex items-center gap-2 rounded-full border border-border bg-background/85 px-5 py-3.5 text-sm font-bold text-foreground transition hover:border-primary/40 hover:text-primary"
              >
                <Download className="size-4 text-primary" />
                <span>{t(locale, "landing_3d.cta_download")}</span>
              </Link>
              <Link
                href="/docs"
                className="inline-flex items-center gap-2 rounded-full border border-transparent px-4 py-3.5 text-sm font-bold text-foreground/80 transition hover:bg-primary/10 hover:text-primary"
              >
                <BookOpen className="size-4" />
                <span>{t(locale, "landing_3d.cta_docs")}</span>
              </Link>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}
