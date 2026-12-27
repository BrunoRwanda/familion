"use client";

import * as React from "react";
import Link from "next/link";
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
    { href: "#features", label: copy.features },
    { href: "#quick-setup", label: copy.quick_setup },
    { href: "#trust", label: copy.trust },
  ];

  return (
    <header className="sticky top-0 z-40 border-b-2 border-editorial-ink/12 bg-editorial-canvas/90 backdrop-blur-md">
      <div className="mx-auto flex max-w-7xl items-center justify-between gap-4 px-4 py-3.5 sm:px-6 lg:px-8">
        {/* Left: Geometric Lion Crest + FAMILION */}
        <a
          href="#top"
          className="group inline-flex items-center focus-visible:outline-none"
        >
          <FamilionBrandLockup tone="light" />
        </a>

        {/* Center: Smooth-Scroll Navigation Links */}
        <nav
          aria-label="Primary"
          className="hidden items-center gap-1 md:flex lg:gap-2"
        >
          {navItems.map((item) => (
            <a
              key={item.href}
              href={item.href}
              className="rounded-full px-3.5 py-1.5 text-sm font-bold tracking-tight text-editorial-ink/80 transition-colors hover:bg-editorial-ink/8 hover:text-editorial-ink"
            >
              {item.label}
            </a>
          ))}
        </nav>

        {/* Right: Bilingual Switcher + Sunflower Gold Pill CTA */}
        <div className="flex items-center gap-2.5">
          <div
            role="group"
            aria-label="Language"
            className="inline-flex items-center rounded-full border-2 border-editorial-ink bg-editorial-paper p-0.5 text-xs font-extrabold"
          >
            <button
              type="button"
              onClick={() => onLocaleChange("en")}
              aria-pressed={locale === "en"}
              className={`cursor-pointer rounded-full px-2.5 py-1 transition-colors ${
                locale === "en"
                  ? "bg-editorial-plum text-editorial-paper"
                  : "text-editorial-ink/70 hover:text-editorial-ink"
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
                  : "text-editorial-ink/70 hover:text-editorial-ink"
              }`}
            >
              {copy.lang_rw}
            </button>
          </div>

          <Link
            href="/app"
            className="hidden cursor-pointer items-center justify-center rounded-full border-2 border-editorial-ink bg-editorial-paper px-4 py-2 text-sm font-extrabold tracking-tight text-editorial-ink transition-colors hover:bg-editorial-plum hover:text-editorial-paper md:inline-flex"
          >
            {copy.open_app}
          </Link>

          <button
            type="button"
            onClick={onOpenQuickStart}
            className="editorial-pill-shadow hidden cursor-pointer items-center justify-center rounded-full border-2 border-editorial-ink bg-editorial-gold px-5 py-2 text-sm font-extrabold tracking-tight text-editorial-ink transition-all sm:inline-flex"
          >
            {copy.start_free_vault}
          </button>

          <button
            type="button"
            aria-label={copy.menu_toggle}
            aria-expanded={mobileOpen}
            onClick={() => setMobileOpen((prev) => !prev)}
            className="inline-flex size-10 cursor-pointer items-center justify-center rounded-full border-2 border-editorial-ink bg-editorial-paper text-editorial-ink md:hidden"
          >
            {mobileOpen ? <X className="size-5" /> : <Menu className="size-5" />}
          </button>
        </div>
      </div>

      {/* Mobile Navigation Tray */}
      {mobileOpen ? (
        <div className="border-t-2 border-editorial-ink/12 bg-editorial-canvas px-4 py-4 md:hidden">
          <nav className="flex flex-col gap-1.5">
            {navItems.map((item) => (
              <a
                key={item.href}
                href={item.href}
                onClick={() => setMobileOpen(false)}
                className="rounded-xl px-3.5 py-2.5 text-sm font-extrabold text-editorial-ink hover:bg-editorial-ink/8"
              >
                {item.label}
              </a>
            ))}
            <Link
              href="/app"
              onClick={() => setMobileOpen(false)}
              className="mt-2 inline-flex h-11 w-full items-center justify-center rounded-full border-2 border-editorial-ink bg-editorial-paper px-5 text-sm font-extrabold text-editorial-ink"
            >
              {copy.open_app}
            </Link>
            <button
              type="button"
              onClick={() => {
                setMobileOpen(false);
                onOpenQuickStart();
              }}
              className="editorial-pill-shadow mt-2 inline-flex h-11 w-full cursor-pointer items-center justify-center rounded-full border-2 border-editorial-ink bg-editorial-gold px-5 text-sm font-extrabold text-editorial-ink"
            >
              {copy.start_free_vault}
            </button>
          </nav>
        </div>
      ) : null}
    </header>
  );
}
