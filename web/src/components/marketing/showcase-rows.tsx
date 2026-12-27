"use client";

import * as React from "react";
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  Eye,
  EyeOff,
  Lock,
  Shield,
  TrendingUp,
  Users,
  Wifi,
} from "lucide-react";
import { Switch } from "@/components/ui/switch";
import type { MarketingCopy } from "@/lib/i18n";
import type { QuickStartIntent } from "./quick-start-modal";
import {
  PeekingCuriousLion,
  PeekingLionPaw,
} from "./illustrations/peeking-mascots";
import {
  ManifestoLionIllustration,
  ManifestoVaultIllustration,
} from "./illustrations/section-illustrations";
import { Reveal } from "./reveal";

interface ShowcaseRowsProps {
  manifestoCopy: MarketingCopy["manifesto"];
  copy: MarketingCopy["showcase"];
  statusConfirmedLabel: string;
  onOpenQuickStart: (intent: QuickStartIntent) => void;
}

export function ShowcaseRows({
  manifestoCopy,
  copy,
  statusConfirmedLabel,
  onOpenQuickStart,
}: ShowcaseRowsProps) {
  const [ledgerFilter, setLedgerFilter] = React.useState<
    "all" | "confirmed" | "overdue"
  >("all");
  const [privatePersonalMode, setPrivatePersonalMode] =
    React.useState<boolean>(true);

  const auditEntries = React.useMemo(
    () => [
      {
        id: "e1",
        title: copy.entry1_title,
        time: copy.entry1_time,
        amount: "$420.00",
        kind: "confirmed" as const,
      },
      {
        id: "e2",
        title: copy.entry2_title,
        time: copy.entry2_time,
        amount: "$1,150.00",
        kind: "confirmed" as const,
      },
      {
        id: "e3",
        title: copy.entry3_title,
        time: copy.entry3_time,
        amount: "$650.00",
        kind: "overdue" as const,
      },
    ],
    [copy]
  );

  const visibleEntries = auditEntries.filter((entry) =>
    ledgerFilter === "all" ? true : entry.kind === ledgerFilter
  );

  return (
    <>
      {/* ==================== SECTION 5: MID-PAGE ILLUSTRATED MANIFESTO ==================== */}
      <section className="py-16 sm:py-24">
        <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
          <Reveal className="grid grid-cols-1 items-center gap-8 md:grid-cols-12">
            <div className="mx-auto w-32 md:col-span-3 md:w-40">
              <ManifestoLionIllustration />
            </div>

            <div className="text-center md:col-span-6">
              <h2 className="font-display-condensed text-4xl leading-[0.9] text-editorial-ink sm:text-6xl">
                <span className="block">{manifestoCopy.headline_line1}</span>
                <span className="mt-1 inline-block rotate-1 rounded-xl bg-editorial-gold px-3 py-0.5 text-editorial-ink">
                  {manifestoCopy.headline_line2}
                </span>
              </h2>
              <p className="mx-auto mt-5 max-w-xl text-base leading-relaxed font-semibold text-editorial-ink/78 sm:text-lg">
                {manifestoCopy.subcopy}
              </p>
            </div>

            <div className="mx-auto w-32 md:col-span-3 md:w-40">
              <ManifestoVaultIllustration />
            </div>
          </Reveal>
        </div>
      </section>

      {/* ==================== SECTION 6: 3 ALTERNATING DEEP-DIVE UI SHOWCASE ROWS ==================== */}
      <section id="features" className="scroll-mt-20 py-12 sm:py-20">
        <div className="mx-auto max-w-7xl space-y-20 px-4 sm:space-y-28 sm:px-6 lg:px-8">
          {/* ---------- ROW 1 (UI Left / Copy Right) — Family Vault & Net Worth ---------- */}
          <Reveal className="grid grid-cols-1 items-center gap-10 lg:grid-cols-12 lg:gap-14">
            <div className="relative lg:col-span-6">
              <PeekingLionPaw className="absolute -bottom-5 -left-3 z-20 -rotate-12" />
              <div className="editorial-card-shadow rounded-3xl border-[3px] border-editorial-ink bg-editorial-plum p-5 text-editorial-paper sm:p-7">
                {/* Signature Sunflower Gold Net Worth Card with Rich Mustard Footer Strip */}
                <div className="overflow-hidden rounded-2xl border-[3px] border-editorial-ink bg-editorial-gold text-editorial-ink shadow-[0_5px_0_0_var(--editorial-ink)]">
                  <div className="p-5">
                    <div className="flex items-center justify-between gap-2">
                      <span className="text-xs font-extrabold tracking-wider uppercase">
                        {copy.net_worth_label}
                      </span>
                      <span className="inline-flex items-center gap-1 rounded-full border border-editorial-ink/25 bg-editorial-paper/65 px-2.5 py-0.5 text-[11px] font-extrabold tabular-nums">
                        <TrendingUp className="size-3" />
                        {copy.net_worth_trend}
                      </span>
                    </div>
                    <div className="mt-2 text-3xl font-black tracking-tight tabular-nums sm:text-4xl">
                      $84,920.50
                    </div>
                  </div>
                  {/* Burnished Rich Mustard Safe-to-Spend Footer Strip */}
                  <div className="flex items-center justify-between border-t-2 border-editorial-ink bg-editorial-mustard px-5 py-2.5 text-xs font-extrabold text-editorial-ink">
                    <span>{copy.safe_to_spend_label}</span>
                    <span className="tabular-nums">{copy.safe_to_spend_value}</span>
                  </div>
                </div>

                {/* Budget Progress • 80% Used */}
                <div className="mt-4 rounded-2xl border border-editorial-violet bg-editorial-aubergine p-4">
                  <div className="flex items-center justify-between text-xs font-bold">
                    <span className="text-editorial-paper">
                      {copy.budget_progress_label}
                    </span>
                    <span className="text-editorial-gold tabular-nums">80%</span>
                  </div>
                  <div className="mt-2.5 h-3 w-full overflow-hidden rounded-full bg-editorial-plum">
                    <div className="h-full w-4/5 rounded-full bg-editorial-gold" />
                  </div>
                </div>

                {/* Spent vs Saved Cards with Emerald Savings Progress */}
                <div className="mt-4 grid grid-cols-2 gap-3.5">
                  <div className="rounded-2xl border border-editorial-violet bg-editorial-aubergine p-4">
                    <span className="text-xs font-bold text-editorial-paper/70">
                      {copy.spent_label}
                    </span>
                    <p className="mt-1 text-xl font-extrabold text-editorial-paper tabular-nums sm:text-2xl">
                      $3,840.00
                    </p>
                    <p className="mt-1 text-[11px] text-editorial-paper/60">
                      {copy.spent_sub}
                    </p>
                  </div>

                  <div className="rounded-2xl border border-editorial-violet bg-editorial-aubergine p-4">
                    <div className="flex items-center justify-between gap-1">
                      <span className="text-xs font-bold text-editorial-paper/70">
                        {copy.saved_label}
                      </span>
                      <span className="rounded-full bg-editorial-emerald/20 px-2 py-0.5 text-[10px] font-extrabold text-editorial-emerald tabular-nums">
                        {copy.saved_badge}
                      </span>
                    </div>
                    <p className="mt-1 text-xl font-extrabold text-editorial-paper tabular-nums sm:text-2xl">
                      $14,200.00
                    </p>
                    <div className="mt-2.5 h-2 w-full overflow-hidden rounded-full bg-editorial-plum">
                      <div className="h-full w-[76%] rounded-full bg-editorial-emerald" />
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <div className="space-y-4 lg:col-span-6">
              <span className="inline-flex items-center rounded-full border-2 border-editorial-ink bg-editorial-paper px-3.5 py-1 text-xs font-extrabold tracking-widest text-editorial-plum uppercase">
                {copy.row1_eyebrow}
              </span>
              <h3 className="font-display-condensed text-4xl leading-[0.92] text-editorial-ink sm:text-5xl">
                {copy.row1_title}
              </h3>
              <p className="max-w-lg text-base leading-relaxed font-medium text-editorial-ink/80 sm:text-lg">
                {copy.row1_body}
              </p>
              <div className="pt-2">
                <button
                  type="button"
                  onClick={() => onOpenQuickStart("family")}
                  className="editorial-pill-shadow inline-flex h-12 cursor-pointer items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-ink px-6 text-sm font-extrabold text-editorial-gold transition-all hover:bg-editorial-plum hover:text-editorial-paper"
                >
                  {copy.row1_cta}
                  <ArrowRight className="size-4" />
                </button>
              </div>
            </div>
          </Reveal>

          {/* ---------- ROW 2 (Copy Left / UI Right) — Informal Loans & Handover Audit Trail ---------- */}
          <Reveal className="grid grid-cols-1 items-center gap-10 lg:grid-cols-12 lg:gap-14">
            <div className="order-2 space-y-4 lg:order-1 lg:col-span-6">
              <span className="inline-flex items-center rounded-full border-2 border-editorial-ink bg-editorial-paper px-3.5 py-1 text-xs font-extrabold tracking-widest text-editorial-plum uppercase">
                {copy.row2_eyebrow}
              </span>
              <h3 className="font-display-condensed text-4xl leading-[0.92] text-editorial-ink sm:text-5xl">
                {copy.row2_title}
              </h3>
              <p className="max-w-lg text-base leading-relaxed font-medium text-editorial-ink/80 sm:text-lg">
                {copy.row2_body}
              </p>
              <div className="pt-2">
                <button
                  type="button"
                  onClick={() => onOpenQuickStart("family")}
                  className="editorial-pill-shadow inline-flex h-12 cursor-pointer items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-gold px-6 text-sm font-extrabold text-editorial-ink transition-all"
                >
                  {copy.row2_cta}
                  <ArrowRight className="size-4" />
                </button>
              </div>
            </div>

            <div className="relative order-1 pt-8 lg:order-2 lg:col-span-6">
              <PeekingCuriousLion className="absolute -top-6 right-6 z-20" />
              <div className="editorial-card-shadow rounded-3xl border-[3px] border-editorial-ink bg-editorial-plum p-5 text-editorial-paper sm:p-7">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="text-sm font-extrabold tracking-tight">
                    {copy.ledger_title}
                  </span>
                  {/* Interactive Ledger Filter Pills */}
                  <div className="inline-flex rounded-full border border-editorial-violet bg-editorial-aubergine p-0.5 text-[11px] font-bold">
                    {(
                      [
                        { id: "all", label: copy.filter_all },
                        { id: "confirmed", label: copy.filter_confirmed },
                        { id: "overdue", label: copy.filter_overdue },
                      ] as const
                    ).map((tab) => (
                      <button
                        key={tab.id}
                        type="button"
                        onClick={() => setLedgerFilter(tab.id)}
                        className={`cursor-pointer rounded-full px-2.5 py-1 transition-colors ${
                          ledgerFilter === tab.id
                            ? "bg-editorial-gold font-extrabold text-editorial-ink"
                            : "text-editorial-paper/75 hover:text-editorial-paper"
                        }`}
                      >
                        {tab.label}
                      </button>
                    ))}
                  </div>
                </div>

                <div className="mt-4 space-y-3">
                  {visibleEntries.map((entry) => {
                    const isOverdue = entry.kind === "overdue";
                    return (
                      <div
                        key={entry.id}
                        className={`flex items-center justify-between gap-3 rounded-2xl border p-4 transition-all ${
                          isOverdue
                            ? "border-editorial-coral/70 bg-editorial-aubergine"
                            : "border-editorial-violet/70 bg-editorial-aubergine"
                        }`}
                      >
                        <div className="flex min-w-0 items-start gap-3">
                          <span
                            className={`mt-0.5 inline-flex size-9 shrink-0 items-center justify-center rounded-xl ${
                              isOverdue
                                ? "bg-editorial-coral/20 text-editorial-coral"
                                : "bg-editorial-emerald/20 text-editorial-emerald"
                            }`}
                          >
                            {isOverdue ? (
                              <AlertTriangle className="size-4" />
                            ) : (
                              <CheckCircle2 className="size-4" />
                            )}
                          </span>
                          <div className="min-w-0">
                            <p className="truncate text-sm font-bold text-editorial-paper">
                              {entry.title}
                            </p>
                            <p className="truncate text-xs text-editorial-paper/65 tabular-nums">
                              {entry.time}
                            </p>
                          </div>
                        </div>

                        <div className="shrink-0 text-right">
                          <p className="text-sm font-extrabold text-editorial-paper tabular-nums">
                            {entry.amount}
                          </p>
                          {isOverdue ? (
                            <span className="mt-0.5 inline-flex items-center rounded-full bg-editorial-coral/20 px-2.5 py-0.5 text-[10px] font-extrabold text-editorial-coral">
                              {copy.badge_overdue}
                            </span>
                          ) : (
                            <span className="mt-0.5 inline-flex items-center rounded-full bg-editorial-emerald/20 px-2.5 py-0.5 text-[10px] font-extrabold text-editorial-emerald">
                              {statusConfirmedLabel}
                            </span>
                          )}
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>
          </Reveal>

          {/* ---------- ROW 3 (UI Left / Copy Right) — Multi-Tenant Privacy & Roles ---------- */}
          <Reveal className="grid grid-cols-1 items-center gap-10 lg:grid-cols-12 lg:gap-14">
            <div className="relative lg:col-span-6">
              <PeekingLionPaw className="absolute -top-5 -left-3 z-20 rotate-[-18deg]" />
              <div className="editorial-card-shadow rounded-3xl border-[3px] border-editorial-ink bg-editorial-plum p-5 text-editorial-paper sm:p-7">
                <div className="flex items-center justify-between">
                  <span className="text-sm font-extrabold">
                    {copy.roles_header}
                  </span>
                  <span className="inline-flex items-center gap-1.5 rounded-full border border-editorial-violet bg-editorial-aubergine px-3 py-1 text-[11px] font-bold text-editorial-gold">
                    <Users className="size-3.5" />3 Roles
                  </span>
                </div>

                {/* Role Rows: Admin, Contributor, Viewer */}
                <div className="mt-3.5 space-y-2.5">
                  <div className="flex items-center justify-between rounded-xl border border-editorial-violet/70 bg-editorial-aubergine px-3.5 py-2.5">
                    <div className="flex items-center gap-2.5">
                      <Shield className="size-4 text-editorial-gold" />
                      <span className="text-xs font-bold">
                        {copy.role_admin_desc}
                      </span>
                    </div>
                    <span className="rounded-full bg-editorial-gold px-2.5 py-0.5 text-[10px] font-extrabold text-editorial-ink">
                      {copy.role_admin}
                    </span>
                  </div>

                  <div className="flex items-center justify-between rounded-xl border border-editorial-violet/70 bg-editorial-aubergine px-3.5 py-2.5">
                    <div className="flex items-center gap-2.5">
                      <Users className="size-4 text-editorial-emerald" />
                      <span className="text-xs font-bold">
                        {copy.role_contributor_desc}
                      </span>
                    </div>
                    <span className="rounded-full border border-editorial-violet bg-editorial-plum px-2.5 py-0.5 text-[10px] font-extrabold text-editorial-paper">
                      {copy.role_contributor}
                    </span>
                  </div>

                  <div className="flex items-center justify-between rounded-xl border border-editorial-violet/70 bg-editorial-aubergine px-3.5 py-2.5">
                    <div className="flex items-center gap-2.5">
                      <Eye className="size-4 text-editorial-paper/75" />
                      <span className="text-xs font-bold">
                        {copy.role_viewer_desc}
                      </span>
                    </div>
                    <span className="rounded-full border border-editorial-violet/70 bg-editorial-aubergine px-2.5 py-0.5 text-[10px] font-bold text-editorial-paper/80">
                      {copy.role_viewer}
                    </span>
                  </div>
                </div>

                {/* Interactive Private Personal Budget Toggle */}
                <div className="mt-4 rounded-2xl border-2 border-editorial-gold/75 bg-editorial-aubergine p-4">
                  <div className="flex items-center justify-between gap-3">
                    <div className="flex items-center gap-2.5">
                      {privatePersonalMode ? (
                        <EyeOff className="size-4 text-editorial-gold" />
                      ) : (
                        <Lock className="size-4 text-editorial-paper/75" />
                      )}
                      <span className="text-xs font-extrabold text-editorial-paper sm:text-sm">
                        {copy.privacy_toggle_label}
                      </span>
                    </div>
                    <Switch
                      checked={privatePersonalMode}
                      onCheckedChange={setPrivatePersonalMode}
                      aria-label={copy.privacy_toggle_label}
                      className="data-checked:bg-editorial-gold"
                    />
                  </div>
                  <p className="mt-2 text-xs text-editorial-paper/75">
                    {privatePersonalMode
                      ? copy.privacy_on_desc
                      : copy.privacy_off_desc}
                  </p>
                </div>

                {/* Offline-First Sync Indicator */}
                <div className="mt-3.5 flex items-center justify-between rounded-xl border border-editorial-violet/60 bg-editorial-aubergine/85 px-3.5 py-2 text-xs font-bold text-editorial-paper/85">
                  <span className="inline-flex items-center gap-2">
                    <span className="size-2 rounded-full bg-editorial-emerald" />
                    {copy.offline_sync_pill}
                  </span>
                  <Wifi className="size-3.5 text-editorial-emerald" />
                </div>
              </div>
            </div>

            <div className="space-y-4 lg:col-span-6">
              <span className="inline-flex items-center rounded-full border-2 border-editorial-ink bg-editorial-paper px-3.5 py-1 text-xs font-extrabold tracking-widest text-editorial-plum uppercase">
                {copy.row3_eyebrow}
              </span>
              <h3 className="font-display-condensed text-4xl leading-[0.92] text-editorial-ink sm:text-5xl">
                {copy.row3_title}
              </h3>
              <p className="max-w-lg text-base leading-relaxed font-medium text-editorial-ink/80 sm:text-lg">
                {copy.row3_body}
              </p>
              <div className="pt-2">
                <button
                  type="button"
                  onClick={() => onOpenQuickStart("personal")}
                  className="editorial-pill-shadow inline-flex h-12 cursor-pointer items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-plum px-6 text-sm font-extrabold text-editorial-paper transition-all hover:bg-editorial-aubergine"
                >
                  {copy.row3_cta}
                  <ArrowRight className="size-4" />
                </button>
              </div>
            </div>
          </Reveal>
        </div>
      </section>
    </>
  );
}
