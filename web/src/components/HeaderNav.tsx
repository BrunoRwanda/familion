"use client";

import React from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { Sun, Moon, Globe, ArrowRight } from "lucide-react";
import { useLedger } from "@/lib/LedgerContext";

export const HeaderNav: React.FC<{ locale: "rw" | "en" }> = ({ locale }) => {
  const pathname = usePathname();
  const { theme, toggleTheme } = useLedger();

  const otherLocale = locale === "rw" ? "en" : "rw";
  const otherLocaleLabel = locale === "rw" ? "EN" : "RW";

  // Preserve subpath when switching locale
  const targetPath = pathname
    ? pathname.replace(new RegExp(`^/${locale}`), `/${otherLocale}`)
    : `/${otherLocale}`;

  const openAppLabel = locale === "rw" ? "Injira muri App" : "Launch App";

  return (
    <header className="sticky top-0 z-40 bg-background/85 backdrop-blur-xl border-b border-border transition-colors pt-safe pl-safe pr-safe no-print">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-16 flex items-center justify-between">
        <div className="flex items-center space-x-6">
          <Link href={`/${locale}`} className="flex items-center space-x-3 group">
            <img
              src="/logo.png"
              alt="Familion Logo"
              width={34}
              height={34}
              className="rounded-full object-contain group-hover:scale-105 transition-transform"
            />
            <span className="font-archivo text-lg font-black tracking-tight text-foreground leading-none">
              Famil<span className="text-[#634f96] dark:text-[#ffc607]">ion</span>
            </span>
          </Link>
        </div>

        <div className="flex items-center space-x-2.5">
          {/* Quick Launch Button to GPUI WASM App */}
          <Link
            href="/app"
            className="inline-flex items-center gap-2 rounded-full px-4 py-1.5 bg-[#634f96] hover:bg-[#7862b0] text-white text-xs font-bold shadow-sm transition"
          >
            <span>{openAppLabel}</span>
            <ArrowRight className="w-3.5 h-3.5" />
          </Link>

          {/* Language Switcher */}
          <Link
            href={targetPath}
            className="inline-flex items-center space-x-1.5 rounded-full px-3 py-1.5 border border-border hover:border-primary/40 bg-background/80 text-xs font-bold text-foreground transition"
            title={`Switch to ${otherLocaleLabel}`}
          >
            <Globe className="w-3.5 h-3.5 text-primary" />
            <span>{otherLocaleLabel}</span>
          </Link>

          {/* Theme Toggle */}
          <button
            onClick={toggleTheme}
            className="rounded-full p-2 border border-border hover:border-primary/40 bg-background/80 text-foreground transition"
            aria-label="Toggle theme"
          >
            {theme === "dark" ? (
              <Sun className="w-4 h-4 text-[#ffc607]" />
            ) : (
              <Moon className="w-4 h-4 text-foreground" />
            )}
          </button>
        </div>
      </div>
    </header>
  );
};
