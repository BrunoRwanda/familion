"use client";

import * as React from "react";
import Image from "next/image";
import {
  Check,
  Copy,
  Layers,
  LayoutGrid,
  Lock,
  Moon,
  SlidersHorizontal,
  Sparkles,
  Sun,
  Users,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { toast } from "@/components/ui/toast";
import { DisplaySection } from "./_components/display-section";
import { InputsSection } from "./_components/inputs-section";
import { OverlaysSection } from "./_components/overlays-section";

const PALETTE = [
  { name: "Primary", hex: "#634f96", role: "Brand CTA" },
  { name: "Primary Hover", hex: "#7862b0", role: "Hover" },
  { name: "Primary Pressed", hex: "#4e3d7a", role: "Pressed" },
  { name: "Primary Deep", hex: "#362958", role: "Elevated" },
  { name: "Royal Gold", hex: "#ffc607", role: "Accent" },
  { name: "Dark Canvas", hex: "#0b090a", role: "Dark BG" },
  { name: "Dark Surface", hex: "#161a1d", role: "Dark Card" },
  { name: "Text Muted", hex: "#b1a7a6", role: "Muted" },
  { name: "Light Border", hex: "#d3d3d3", role: "Divider" },
  { name: "Light Canvas", hex: "#f5f3f4", role: "Light BG" },
  { name: "Pure White", hex: "#ffffff", role: "Light Card" },
  { name: "Success", hex: "#2a9d8f", role: "Inflow" },
  { name: "Warning", hex: "#e76f51", role: "Pending" },
  { name: "Error", hex: "#e5383b", role: "Blocked" },
] as const;

const LOGO_LOCKUPS = [
  {
    label: "Primary on Light",
    surface: "#F5F3F4",
    src: "/branding/logo.png",
    cardClass: "bg-[#f5f3f4] text-[#0b090a] border-[#d3d3d3]",
    pillClass: "bg-[#0b090a]/8 text-[#161a1d]",
  },
  {
    label: "Primary on Dark",
    surface: "#161A1D",
    src: "/branding/logo.png",
    cardClass: "bg-[#161a1d] text-white border-white/10",
    pillClass: "bg-white/10 text-[#b1a7a6]",
  },
  {
    label: "White Monochrome",
    surface: "#362958",
    src: "/branding/logo-white.png",
    cardClass: "bg-primary-deep text-white border-primary-hover/35",
    pillClass: "bg-white/12 text-white/80",
  },
  {
    label: "Black Monochrome",
    surface: "#FFFFFF",
    src: "/branding/logo-black.png",
    cardClass: "bg-white text-[#0b090a] border-[#d3d3d3]",
    pillClass: "bg-[#0b090a]/8 text-[#161a1d]",
  },
] as const;

export default function DesignSystemPage() {
  const [dark, setDark] = React.useState(true);
  const [scope, setScope] = React.useState<"FAMILY" | "PERSONAL">("FAMILY");
  const [copiedHex, setCopiedHex] = React.useState<string | null>(null);

  const toggleTheme = () => {
    const next = !dark;
    setDark(next);
    document.documentElement.classList.toggle("dark", next);
  };

  const copyHex = (hex: string, name: string) => {
    void navigator.clipboard?.writeText(hex);
    setCopiedHex(hex);
    setTimeout(() => {
      setCopiedHex((prev) => (prev === hex ? null : prev));
    }, 1400);
    toast({
      type: "info",
      title: `Copied ${hex.toUpperCase()}`,
      description: `${name} design token copied to clipboard.`,
    });
  };

  return (
    <div id="top" className="relative min-h-screen overflow-x-clip bg-background text-foreground">
      {/* Ambient Studio Keylight strictly from Royal Purple & Gold tokens */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-96 opacity-75 dark:opacity-100"
        style={{
          background:
            "radial-gradient(65% 55% at 50% 0%, rgba(99, 79, 150, 0.22) 0%, rgba(54, 41, 88, 0.08) 52%, transparent 100%)",
        }}
      />

      <header className="sticky top-0 z-30 border-b border-border/80 bg-background/82 backdrop-blur-xl">
        <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-4 py-3.5 sm:px-6">
          <div className="flex items-center gap-3.5">
            <div className="flex size-10 items-center justify-center rounded-xl border border-primary-hover/30 bg-primary-deep/90 p-1.5 shadow-sm">
              <Image
                src="/branding/logo.png"
                alt="Familion Logo"
                width={30}
                height={30}
                className="object-contain"
                priority
              />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <span className="text-base font-black tracking-tight">
                  <span className="text-primary dark:text-primary-hover">FAMI</span>
                  <span className="text-secondary">LION</span>
                </span>
                <Badge variant="gold">shadcn v4</Badge>
              </div>
              <p className="text-xs text-muted-foreground">
                Royal Purple &amp; Gold Component System &amp; Brand Rules
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2.5">
            <div
              role="group"
              aria-label="Active ledger scope"
              className="inline-flex items-center rounded-xl border border-border bg-card p-1 shadow-2xs"
            >
              <button
                type="button"
                onClick={() => {
                  setScope("FAMILY");
                  toast({
                    type: "info",
                    title: "FAMILY Scope Active",
                    description: "Shared family custody wallets and Mother's Report enabled.",
                  });
                }}
                className={`inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-bold transition-all ${
                  scope === "FAMILY"
                    ? "bg-primary text-primary-foreground shadow-xs"
                    : "text-muted-foreground hover:text-foreground"
                }`}
              >
                <Users className="size-3.5" />
                FAMILY
              </button>
              <button
                type="button"
                onClick={() => {
                  setScope("PERSONAL");
                  toast({
                    type: "info",
                    title: "PERSONAL Scope Active",
                    description: "Cryptographically isolated by PostgreSQL RLS.",
                  });
                }}
                className={`inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-bold transition-all ${
                  scope === "PERSONAL"
                    ? "bg-primary text-primary-foreground shadow-xs"
                    : "text-muted-foreground hover:text-foreground"
                }`}
              >
                <Lock className="size-3.5" />
                PERSONAL
              </button>
            </div>

            <Button variant="outline" size="sm" onClick={toggleTheme}>
              {dark ? <Moon /> : <Sun />}
              {dark ? "Dark" : "Light"}
            </Button>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-6xl space-y-8 px-4 py-8 sm:px-6">
        {/* Foundations: Brand Lockups & 10-Color Tokens */}
        <section className="space-y-5">
          <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
            {LOGO_LOCKUPS.map((item) => (
              <Card
                key={item.label}
                className={`group items-center justify-between p-5 transition-transform duration-200 hover:-translate-y-0.5 ${item.cardClass}`}
              >
                <div className="flex w-full items-center justify-end">
                  <span
                    className={`rounded-md px-2 py-0.5 font-mono text-[10px] font-semibold ${item.pillClass}`}
                  >
                    {item.surface}
                  </span>
                </div>
                <div className="my-2 flex size-20 items-center justify-center">
                  <Image
                    src={item.src}
                    alt={item.label}
                    width={68}
                    height={68}
                    className="object-contain transition-transform duration-200 group-hover:scale-105"
                  />
                </div>
                <span className="text-xs font-bold tracking-tight">{item.label}</span>
              </Card>
            ))}
          </div>

          <Card>
            <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
              <div>
                <CardTitle>Familion 10-Color Royal Purple &amp; Gold Tokens</CardTitle>
                <CardDescription>
                  Single source of truth across GPUI Desktop, Mobile, and Next.js Web — click any swatch to copy hex
                </CardDescription>
              </div>
              <Badge variant="gold">14 Semantic Swatches</Badge>
            </CardHeader>
            <CardContent className="grid grid-cols-2 gap-3 sm:grid-cols-4 lg:grid-cols-7">
              {PALETTE.map((c) => {
                const isCopied = copiedHex === c.hex;
                return (
                  <button
                    key={c.name}
                    type="button"
                    onClick={() => copyHex(c.hex, c.name)}
                    className="group flex cursor-pointer flex-col rounded-xl border border-border bg-background/55 p-2 text-left shadow-2xs transition-all duration-150 hover:-translate-y-0.5 hover:border-primary-hover/55 hover:bg-card focus-visible:ring-2 focus-visible:ring-ring"
                  >
                    <div
                      className="relative mb-2 flex h-11 w-full items-end justify-between rounded-lg border border-black/12 p-1.5 shadow-[inset_0_1px_0_rgba(255,255,255,0.2)] dark:border-white/12"
                      style={{ backgroundColor: c.hex }}
                    >
                      <span className="rounded bg-black/45 px-1.5 py-0.5 text-[9px] font-bold tracking-wide text-white backdrop-blur-xs">
                        {c.role}
                      </span>
                    </div>
                    <div className="flex w-full items-center justify-between gap-1">
                      <span className="truncate text-xs font-bold">{c.name}</span>
                      {isCopied ? (
                        <Check className="size-3.5 shrink-0 text-success" />
                      ) : (
                        <Copy className="size-3 shrink-0 text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100" />
                      )}
                    </div>
                    <span className="font-mono text-[11px] text-muted-foreground">
                      {isCopied ? "COPIED" : c.hex.toUpperCase()}
                    </span>
                  </button>
                );
              })}
            </CardContent>
          </Card>
        </section>

        {/* Full shadcn/ui v4 Component Catalog */}
        <Tabs defaultValue="all" className="w-full">
          <div className="overflow-x-auto pb-1 no-scrollbar">
            <TabsList className="w-full sm:w-fit">
              <TabsTrigger value="all">
                <Layers /> All Components (30+)
              </TabsTrigger>
              <TabsTrigger value="inputs">
                <SlidersHorizontal /> Buttons &amp; Forms
              </TabsTrigger>
              <TabsTrigger value="display">
                <LayoutGrid /> Cards &amp; Data Display
              </TabsTrigger>
              <TabsTrigger value="overlays">
                <Sparkles /> Alerts, Toasts &amp; Overlays
              </TabsTrigger>
            </TabsList>
          </div>

          <TabsContent value="all" className="space-y-8">
            <InputsSection />
            <DisplaySection scope={scope} />
            <OverlaysSection />
          </TabsContent>
          <TabsContent value="inputs">
            <InputsSection />
          </TabsContent>
          <TabsContent value="display">
            <DisplaySection scope={scope} />
          </TabsContent>
          <TabsContent value="overlays">
            <OverlaysSection />
          </TabsContent>
        </Tabs>
      </main>
    </div>
  );
}
