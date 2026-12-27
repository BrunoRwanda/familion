"use client";

import * as React from "react";
import {
  ArrowRight,
  EyeOff,
  FileCheck2,
  LockKeyhole,
  ShieldCheck,
  WifiOff,
} from "lucide-react";
import { interpolate, type MarketingCopy } from "@/lib/i18n";
import type { QuickStartIntent } from "./quick-start-modal";
import {
  LionShieldPadlockIllustration,
  OnboardingVaultGlowIllustration,
} from "./illustrations/section-illustrations";
import { Reveal } from "./reveal";

interface OnboardingTrustSectionsProps {
  onboardingCopy: MarketingCopy["onboarding"];
  trustCopy: MarketingCopy["trust"];
  onOpenQuickStart: (intent: QuickStartIntent) => void;
}

export function OnboardingTrustSections({
  onboardingCopy,
  trustCopy,
  onOpenQuickStart,
}: OnboardingTrustSectionsProps) {
  const [activeStep, setActiveStep] = React.useState<number>(0);

  const steps = [
    {
      num: onboardingCopy.step1_num,
      title: onboardingCopy.step1_title,
      detail: onboardingCopy.step1_detail,
    },
    {
      num: onboardingCopy.step2_num,
      title: onboardingCopy.step2_title,
      detail: onboardingCopy.step2_detail,
    },
    {
      num: onboardingCopy.step3_num,
      title: onboardingCopy.step3_detail ? onboardingCopy.step3_title : "",
      detail: onboardingCopy.step3_detail,
    },
  ];

  const trustBadges = [
    { label: trustCopy.badge_private, icon: EyeOff },
    { label: trustCopy.badge_audit, icon: FileCheck2 },
    { label: trustCopy.badge_roles, icon: ShieldCheck },
    { label: trustCopy.badge_offline, icon: WifiOff },
    { label: trustCopy.badge_encrypted, icon: LockKeyhole },
  ];

  return (
    <>
      {/* ==================== SECTION 8: QUICK ONBOARDING ("GET STARTED IN MINUTES") ==================== */}
      <section id="quick-setup" className="scroll-mt-20 py-16 sm:py-24">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
          <div className="grid grid-cols-1 items-center gap-10 lg:grid-cols-12 lg:gap-12">
            {/* Left Column: Headline, Gold Pill Badge, Dark-Aubergine 3-Step Interactive Card */}
            <Reveal className="space-y-5 lg:col-span-6">
              <span className="inline-flex items-center rounded-full border-2 border-editorial-ink bg-editorial-gold px-4 py-1 text-xs font-extrabold tracking-wide text-editorial-ink uppercase shadow-[0_3px_0_0_var(--editorial-ink)]">
                {onboardingCopy.badge}
              </span>

              <h2 className="font-display-condensed text-4xl leading-[0.9] text-editorial-ink sm:text-6xl">
                <span className="block">{onboardingCopy.headline_line1}</span>
                <span className="block">{onboardingCopy.headline_line2}</span>
              </h2>

              <p className="max-w-lg text-base font-medium text-editorial-ink/78">
                {onboardingCopy.subcopy}
              </p>

              {/* Dark Aubergine 3-Step Interactive Preview Card */}
              <div className="editorial-card-shadow rounded-3xl border-[3px] border-editorial-ink bg-editorial-aubergine p-5 text-editorial-paper sm:p-6">
                <div className="space-y-3">
                  {steps.map((step, idx) => {
                    const isSelected = idx === activeStep;
                    return (
                      <button
                        key={step.num}
                        type="button"
                        onClick={() => setActiveStep(idx)}
                        aria-pressed={isSelected}
                        className={`w-full cursor-pointer rounded-2xl border-2 p-4 text-left transition-all ${
                          isSelected
                            ? "border-editorial-gold bg-editorial-plum"
                            : "border-editorial-violet/60 bg-editorial-aubergine hover:border-editorial-violet"
                        }`}
                      >
                        <div className="flex items-center gap-3.5">
                          <span
                            className={`inline-flex size-9 shrink-0 items-center justify-center rounded-xl font-extrabold tabular-nums ${
                              isSelected
                                ? "bg-editorial-gold text-editorial-ink"
                                : "bg-editorial-plum text-editorial-gold"
                            }`}
                          >
                            {step.num}
                          </span>
                          <span className="text-sm font-extrabold text-editorial-paper sm:text-base">
                            {step.title}
                          </span>
                        </div>
                        {isSelected ? (
                          <p className="mt-2.5 pl-12.5 text-xs leading-relaxed text-editorial-paper/80 sm:text-sm">
                            {step.detail}
                          </p>
                        ) : null}
                      </button>
                    );
                  })}
                </div>

                <div className="mt-5">
                  <button
                    type="button"
                    onClick={() => onOpenQuickStart("family")}
                    className="editorial-pill-shadow inline-flex h-11 w-full cursor-pointer items-center justify-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-gold px-6 text-sm font-extrabold text-editorial-ink transition-all"
                  >
                    {interpolate(onboardingCopy.card_cta, {
                      step: steps[activeStep]?.num ?? "01",
                    })}
                    <ArrowRight className="size-4" />
                  </button>
                </div>
              </div>
            </Reveal>

            {/* Right Column: Glowing Purple Vault Opening with Sunflower Gold Light & Magnifying Glass */}
            <Reveal delayMs={110} className="lg:col-span-6">
              <div className="mx-auto max-w-md lg:max-w-lg">
                <OnboardingVaultGlowIllustration />
              </div>
            </Reveal>
          </div>
        </div>
      </section>

      {/* ==================== SECTION 9: TRUST & PRIVACY ("BUILT FOR TRUST, DESIGNED TO KEEP PRIVACY") ==================== */}
      <section id="trust" className="scroll-mt-20 py-16 sm:py-24">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
          <div className="grid grid-cols-1 items-center gap-10 lg:grid-cols-12 lg:gap-12">
            {/* Left Column: Lion Shield & Padlock Illustration */}
            <Reveal className="lg:col-span-5">
              <div className="mx-auto max-w-sm lg:max-w-md">
                <LionShieldPadlockIllustration />
              </div>
            </Reveal>

            {/* Right Column: Bold Headline, Copy, Gold & Purple Pill Buttons */}
            <Reveal delayMs={90} className="space-y-5 lg:col-span-7">
              <h2 className="font-display-condensed text-4xl leading-[0.9] text-editorial-ink sm:text-6xl">
                <span className="block">{trustCopy.headline_line1}</span>
                <span className="block">{trustCopy.headline_line2}</span>
              </h2>

              <p className="max-w-2xl text-base leading-relaxed font-medium text-editorial-ink/80 sm:text-lg">
                {trustCopy.body}
              </p>

              <div className="flex flex-wrap items-center gap-3.5 pt-2">
                <button
                  type="button"
                  onClick={() => onOpenQuickStart("family")}
                  className="editorial-pill-shadow inline-flex h-12 cursor-pointer items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-gold px-7 text-sm font-extrabold text-editorial-ink transition-all"
                >
                  {trustCopy.cta_gold}
                  <ArrowRight className="size-4" />
                </button>
                <a
                  href="#quick-setup"
                  className="editorial-pill-shadow inline-flex h-12 items-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-plum px-6 text-sm font-extrabold text-editorial-paper transition-colors hover:bg-editorial-aubergine"
                >
                  {trustCopy.cta_purple}
                </a>
              </div>
            </Reveal>
          </div>

          {/* Horizontal Row of 5 Monochrome Trust Badges */}
          <Reveal delayMs={150} className="mt-12">
            <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
              {trustBadges.map((badge) => {
                const Icon = badge.icon;
                return (
                  <div
                    key={badge.label}
                    className="flex items-center gap-3 rounded-2xl border-2 border-editorial-ink bg-editorial-paper px-4 py-3.5 shadow-[0_4px_0_0_var(--editorial-ink)]"
                  >
                    <span className="inline-flex size-9 shrink-0 items-center justify-center rounded-xl border border-editorial-ink bg-editorial-canvas text-editorial-ink">
                      <Icon className="size-4" />
                    </span>
                    <span className="text-xs font-extrabold tracking-tight text-editorial-ink sm:text-sm">
                      {badge.label}
                    </span>
                  </div>
                );
              })}
            </div>
          </Reveal>
        </div>
      </section>
    </>
  );
}
