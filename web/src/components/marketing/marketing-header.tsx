"use client";

import * as React from "react";
import { Menu, X } from "lucide-react";
import type { Locale, MarketingCopy } from "@/lib/i18n";
import { FamilionBrandLockup } from "./brand-logo";

interface MarketingHeaderProps {
  locale: Locale;
  onLocaleChange: (locale: Locale) => void;
  onOpenQuickStart: () => void;
  copy: MarketingCopy["nav"];
}

export function MarketingHeader({
  locale,
  onLocaleChange,
  onOpenQuickStart,
  copy,
}: MarketingHeaderProps) {
  const [mobileOpen, setMobileOpen] = React.useState(false);

  const navItems = [
    { href: "#how-it-works", label: copy.how_it_works },
    { href: "#privacy", label: copy.privacy },
    { href: "#start", label: copy.start },
  ];

  return (
    <header className="sticky top-0 z-40 border-b border-editorial-plum/12 bg-editorial-canvas/92 backdrop-blur-md">
      <div className="mx-auto flex max-w-6xl items-center justify-between gap-4 px-5 py-4 sm:px-8">
        {/* Left: Finalized Dark Purple Lion Logo + FAMILION */}
        <a
          href="#top"
          className="inline-flex items-center focus-visible:outline-none"
        >
          <FamilionBrandLockup tone="light" />
        </a>

        {/* Center: 3 Clean Smooth-Scroll Links */}
        <nav aria-label="Primary" className="hidden items-center gap-8 md:flex">
          {navItems.map((item) => (
            <a
              key={item.href}
              href={item.href}
              className="text-sm font-semibold tracking-tight text-editorial-ink/72 transition-colors hover:text-editorial-ink"
            >
              {item.label}
            </a>
          ))}
        </nav>

        {/* Right: Quiet Locale Toggle + Flat Sunflower Gold Pill Button */}
        <div className="flex items-center gap-3">
          <div
            role="group"
            aria-label="Language"
            className="editorial-hairline-light inline-flex items-center rounded-full bg-editorial-paper/70 p-0.5 text-xs font-bold"
          >
            <button
              type="button"
              onClick={() => onLocaleChange("en")}
              aria-pressed={locale === "en"}
              className={`cursor-pointer rounded-full px-2.5 py-1 transition-colors ${
                locale === "en"
                  ? "bg-editorial-plum text-editorial-paper"
                  : "text-editorial-ink/60 hover:text-editorial-ink"
              }`}
            >
              {copy.lang_en}
            </button>
            <button
              type="button"
              onClick={() => onLocaleChange("rw")}
              aria-pressed={locale === "rw"}
              className={`cursor-pointer rounded-full px-2.5 py-1 transition-colors ${
                locale === "rw"
                  ? "bg-editorial-plum text-editorial-paper"
                  : "text-editorial-ink/60 hover:text-editorial-ink"
              }`}
            >
              {copy.lang_rw}
            </button>
          </div>

          <button
            type="button"
            onClick={onOpenQuickStart}
            className="hidden cursor-pointer items-center justify-center rounded-full bg-editorial-gold px-5 py-2.5 text-sm font-bold tracking-tight text-editorial-ink transition-opacity hover:opacity-90 sm:inline-flex"
          >
            {copy.start_free_vault}
          </button>

          <button
            type="button"
            aria-label={copy.menu_toggle}
            aria-expanded={mobileOpen}
            onClick={() => setMobileOpen((prev) => !prev)}
            className="editorial-hairline-light inline-flex size-10 cursor-pointer items-center justify-center rounded-full bg-editorial-paper text-editorial-ink md:hidden"
          >
            {mobileOpen ? <X className="size-4" /> : <Menu className="size-4" />}
          </button>
        </div>
      </div>

      {/* Mobile Navigation */}
      {mobileOpen ? (
        <div className="border-t border-editorial-plum/12 bg-editorial-canvas px-5 py-4 md:hidden">
          <nav className="flex flex-col gap-1">
            {navItems.map((item) => (
              <a
                key={item.href}
                href={item.href}
                onClick={() => setMobileOpen(false)}
                className="rounded-lg px-2 py-2.5 text-sm font-semibold text-editorial-ink/85 hover:text-editorial-ink"
              >
                {item.label}
              </a>
            ))}
            <button
              type="button"
              onClick={() => {
                setMobileOpen(false);
                onOpenQuickStart();
              }}
              className="mt-2 inline-flex h-11 w-full cursor-pointer items-center justify-center rounded-full bg-editorial-gold px-5 text-sm font-bold text-editorial-ink"
            >
              {copy.start_free_vault}
            </button>
          </nav>
        </div>
      ) : null}
    </header>
  );
}
