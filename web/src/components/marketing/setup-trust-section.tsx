"use client";

import * as React from "react";
import { FileCheck2, Lock, WifiOff } from "lucide-react";
import type { MarketingCopy } from "@/lib/i18n";
import { Reveal } from "./reveal";

interface SetupTrustSectionProps {
  copy: MarketingCopy["setup_trust"];
}

export function SetupTrustSection({ copy }: SetupTrustSectionProps) {
  const steps = [
    { num: copy.step1_num, text: copy.step1_text },
    { num: copy.step2_num, text: copy.step2_text },
    { num: copy.step3_num, text: copy.step3_text },
  ];

  const guarantees = [
    {
      title: copy.trust1_title,
      desc: copy.trust1_desc,
      icon: Lock,
    },
    {
      title: copy.trust2_title,
      desc: copy.trust2_desc,
      icon: FileCheck2,
    },
    {
      title: copy.trust3_title,
      desc: copy.trust3_desc,
      icon: WifiOff,
    },
  ];

  return (
    <section
      id="privacy"
      className="scroll-mt-20 py-20 sm:py-28 lg:py-32"
    >
      <div className="mx-auto max-w-6xl px-5 sm:px-8">
        <div className="grid grid-cols-1 gap-16 md:grid-cols-2 lg:gap-20">
          {/* Left Column: START IN MINUTES */}
          <Reveal>
            <h2 className="font-display-condensed text-3xl text-editorial-ink sm:text-4xl">
              {copy.setup_heading}
            </h2>

            <ol className="mt-8 divide-y divide-editorial-plum/12 border-y border-editorial-plum/12">
              {steps.map((step) => (
                <li
                  key={step.num}
                  className="flex items-baseline gap-5 py-5"
                >
                  <span className="font-display-condensed text-xl text-editorial-plum tabular-nums">
                    {step.num}
                  </span>
                  <span className="text-base font-semibold text-editorial-ink">
                    {step.text}
                  </span>
                </li>
              ))}
            </ol>
          </Reveal>

          {/* Right Column: BUILT FOR TRUST */}
          <Reveal delayMs={80}>
            <h2 className="font-display-condensed text-3xl text-editorial-ink sm:text-4xl">
              {copy.trust_heading}
            </h2>

            <ul className="mt-8 space-y-6">
              {guarantees.map((item) => {
                const Icon = item.icon;
                return (
                  <li key={item.title} className="flex items-start gap-4">
                    <Icon
                      className="mt-0.5 size-5 shrink-0 text-editorial-plum"
                      strokeWidth={1.75}
                    />
                    <div>
                      <h3 className="text-base font-bold text-editorial-ink">
                        {item.title}
                      </h3>
                      <p className="mt-1 text-sm leading-relaxed font-medium text-editorial-ink/70">
                        {item.desc}
                      </p>
                    </div>
                  </li>
                );
              })}
            </ul>
          </Reveal>
        </div>
      </div>
    </section>
  );
}
