"use client";

import * as React from "react";
import {
  ArrowLeftRight,
  Bell,
  Bold,
  CheckCircle2,
  Download,
  FileSearch,
  Italic,
  Plus,
  RefreshCw,
  Search,
  Share2,
  ShieldCheck,
  Underline,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ButtonGroup } from "@/components/ui/button-group";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import {
  InputOTP,
  InputOTPGroup,
  InputOTPSeparator,
  InputOTPSlot,
} from "@/components/ui/input-otp";
import { Kbd } from "@/components/ui/kbd";
import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Slider } from "@/components/ui/slider";
import { Spinner } from "@/components/ui/spinner";
import { Switch } from "@/components/ui/switch";
import { Textarea } from "@/components/ui/textarea";
import { Toggle } from "@/components/ui/toggle";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { toast } from "@/components/ui/toast";

const CURRENCIES = ["RWF", "USD", "EUR"] as const;
const MONTHLY_POOL_RWF = 400_000;

export function InputsSection() {
  const [syncing, setSyncing] = React.useState(false);
  const [offlineSync, setOfflineSync] = React.useState(true);
  const [includeReport, setIncludeReport] = React.useState(true);
  const [wallet, setWallet] = React.useState("bk");
  const [role, setRole] = React.useState("custodian");
  const [currency, setCurrency] = React.useState<(typeof CURRENCIES)[number]>("RWF");
  const [budgetPct, setBudgetPct] = React.useState<number[]>([65]);
  const [otp, setOtp] = React.useState("4829");
  const [pinnedNote, setPinnedNote] = React.useState(false);
  const [textStyles, setTextStyles] = React.useState<string[]>(["bold"]);
  const searchInputRef = React.useRef<HTMLInputElement>(null);

  React.useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        searchInputRef.current?.focus();
        toast({
          type: "info",
          title: "Ledger Quick Entry Focused",
          description: "Ready to enter transaction description.",
        });
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const runSync = () => {
    setSyncing(true);
    setTimeout(() => {
      setSyncing(false);
      toast({
        type: "success",
        title: "Offline Queue Synced",
        description: "All local SQLite mutations committed cleanly.",
      });
    }, 650);
  };

  const pct = budgetPct[0] ?? 65;
  const capAmountRwf = Math.trunc((MONTHLY_POOL_RWF * pct) / 100);

  return (
    <div className="space-y-6">
      {/* Buttons, ButtonGroup, Toggle, Spinner, Kbd */}
      <Card>
        <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
          <div>
            <CardTitle>Button, ButtonGroup, Toggle, Spinner &amp; Kbd</CardTitle>
            <CardDescription>
              Tactile shadcn v4 action primitives styled with Royal Purple (#634F96) and Royal Gold (#FFC607)
            </CardDescription>
          </div>
          <Badge variant="outline">Active Currency: {currency}</Badge>
        </CardHeader>
        <CardContent className="space-y-5">
          <div className="flex flex-wrap items-center gap-2.5">
            <Button
              onClick={() =>
                toast({
                  type: "success",
                  title: "Transaction Recorded",
                  description: `Logged inflow in ${currency} ledger.`,
                })
              }
            >
              <Plus /> Record Transaction
            </Button>
            <Button
              variant="gold"
              onClick={() =>
                toast({
                  type: "info",
                  title: "Mother's Report Link Copied",
                  description: "Zero-login summary ready to paste in WhatsApp.",
                })
              }
            >
              <Share2 /> Share Report
            </Button>
            <Button
              variant="secondary"
              onClick={() =>
                toast({
                  type: "success",
                  title: "RLS Vault Isolation Verified",
                  description: "PERSONAL and FAMILY scopes are strictly isolated.",
                })
              }
            >
              <ShieldCheck /> Vault Security
            </Button>
            <Button
              variant="outline"
              onClick={() =>
                toast({
                  type: "info",
                  title: "Custody Handover Ready",
                  description: "Transfers between custodians preserve net family balance.",
                })
              }
            >
              <ArrowLeftRight /> Custody Handover
            </Button>
            <Button
              variant="ghost"
              onClick={() =>
                toast({
                  type: "info",
                  title: "Exporting Bilingual Ledger",
                  description: `Generating ${currency} audit summary (EN / RW).`,
                })
              }
            >
              <Download /> Export Ledger
            </Button>
            <Button
              variant="destructive"
              onClick={() =>
                toast({
                  type: "error",
                  title: "Magic Token Revoked",
                  description: "Previous zero-login report URLs are now invalidated.",
                })
              }
            >
              Revoke Token
            </Button>
            <Button
              variant="link"
              onClick={() =>
                toast({
                  type: "info",
                  title: "Audit Log Verified",
                  description: "14 signed custody events in current cycle.",
                })
              }
            >
              <FileSearch /> View Audit Log
            </Button>
          </div>

          <div className="flex flex-wrap items-center gap-3 border-t border-border/75 pt-4">
            <Button
              size="xs"
              variant="outline"
              onClick={() => toast({ type: "info", title: "Extra Small Action" })}
            >
              Extra Small
            </Button>
            <Button
              size="sm"
              variant="outline"
              onClick={() => toast({ type: "info", title: "Small Action" })}
            >
              Small
            </Button>
            <Button
              size="default"
              onClick={() => toast({ type: "info", title: "Default Action" })}
            >
              Default
            </Button>
            <Button
              size="lg"
              variant="secondary"
              onClick={() => toast({ type: "info", title: "Large Action" })}
            >
              Large
            </Button>
            <Button
              size="icon"
              variant="outline"
              aria-label="Custody Alerts"
              onClick={() =>
                toast({
                  type: "warning",
                  title: "1 Pending Handover",
                  description: "Mama Marie has RWF 85,000 awaiting confirmation.",
                })
              }
            >
              <Bell />
            </Button>
            <Button onClick={runSync} disabled={syncing}>
              {syncing ? <Spinner /> : <RefreshCw />}
              {syncing ? "Syncing..." : "Sync Queue"}
            </Button>

            <ButtonGroup>
              {CURRENCIES.map((curr) => (
                <Button
                  key={curr}
                  variant={currency === curr ? "default" : "outline"}
                  size="sm"
                  onClick={() => {
                    setCurrency(curr);
                    toast({
                      type: "info",
                      title: `Display Currency: ${curr}`,
                      description: "Integer ledger precision active.",
                    });
                  }}
                >
                  {curr}
                </Button>
              ))}
            </ButtonGroup>

            <button
              type="button"
              onClick={() => {
                searchInputRef.current?.focus();
                toast({
                  type: "info",
                  title: "Focused Description Input",
                  description: "Shortcut Ctrl + K triggered.",
                });
              }}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-border bg-background/60 px-2.5 py-1.5 text-xs font-medium text-muted-foreground transition-colors hover:border-primary-hover/50 hover:text-foreground"
            >
              <Search className="size-3.5" />
              <span>Quick Focus</span>
              <Kbd>Ctrl</Kbd>
              <Kbd>K</Kbd>
            </button>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-4 border-t border-border/75 pt-4">
            <div className="flex flex-wrap items-center gap-3">
              <Toggle
                variant="outline"
                pressed={pinnedNote}
                onPressedChange={(v) => setPinnedNote(v)}
                aria-label="Highlight receipt"
              >
                <ShieldCheck className="size-4" />
                {pinnedNote ? "Verified Receipt" : "Verify Receipt"}
              </Toggle>

              <ToggleGroup
                variant="outline"
                value={textStyles}
                onValueChange={(vals) => setTextStyles(vals)}
              >
                <ToggleGroupItem value="bold" aria-label="Bold">
                  <Bold className="size-4" />
                </ToggleGroupItem>
                <ToggleGroupItem value="italic" aria-label="Italic">
                  <Italic className="size-4" />
                </ToggleGroupItem>
                <ToggleGroupItem value="underline" aria-label="Underline">
                  <Underline className="size-4" />
                </ToggleGroupItem>
              </ToggleGroup>
            </div>

            <span
              className={`text-xs text-muted-foreground ${
                textStyles.includes("bold") ? "font-bold text-foreground" : ""
              } ${textStyles.includes("italic") ? "italic" : ""} ${
                textStyles.includes("underline") ? "underline underline-offset-4" : ""
              }`}
            >
              Receipt Memo Formatting Preview
            </span>
          </div>
        </CardContent>
      </Card>

      {/* Inputs, Select, Textarea, Checkbox, Radio, Switch, Slider, InputOTP */}
      <div className="grid grid-cols-1 gap-5 md:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Input, Select, Textarea &amp; InputOTP</CardTitle>
            <CardDescription>
              High-contrast form entry primitives for ledger &amp; custody flows
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="space-y-1.5">
              <Label htmlFor="tx-title">Description</Label>
              <Input
                ref={searchInputRef}
                id="tx-title"
                placeholder="Kimironko market groceries & household supplies"
              />
            </div>

            <div className="space-y-1.5">
              <Label>Custody Wallet (Select)</Label>
              <Select value={wallet} onValueChange={(v) => v && setWallet(v)}>
                <SelectTrigger className="w-full">
                  <SelectValue placeholder="Choose custody wallet" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="bk">Bank of Kigali — Family Vault</SelectItem>
                  <SelectItem value="momo">MTN MoMo — Jean Custodian</SelectItem>
                  <SelectItem value="cash">Cash in Hand — Mama Marie</SelectItem>
                </SelectContent>
              </Select>
            </div>

            <div className="space-y-1.5">
              <Label htmlFor="tx-note">Custodian Notes (Textarea)</Label>
              <Textarea
                id="tx-note"
                placeholder="Optional receipt reference or custodian handover note..."
                rows={2}
              />
            </div>

            <div className="space-y-2">
              <div className="flex items-center justify-between">
                <Label>Handover Verification PIN (InputOTP)</Label>
                {otp.length === 4 ? (
                  <span className="inline-flex items-center gap-1 text-[11px] font-semibold text-success">
                    <CheckCircle2 className="size-3.5" /> 4-Digit PIN Ready
                  </span>
                ) : (
                  <span className="text-[11px] text-muted-foreground">Enter 4 digits</span>
                )}
              </div>
              <InputOTP maxLength={4} value={otp} onValueChange={setOtp}>
                <InputOTPGroup>
                  <InputOTPSlot index={0} />
                  <InputOTPSlot index={1} />
                </InputOTPGroup>
                <InputOTPSeparator />
                <InputOTPGroup>
                  <InputOTPSlot index={2} />
                  <InputOTPSlot index={3} />
                </InputOTPGroup>
              </InputOTP>
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Switch, Checkbox, RadioGroup &amp; Slider</CardTitle>
            <CardDescription>
              Tactile selection cards and integer threshold controls
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-5">
            <div className="flex items-center justify-between gap-3 rounded-xl border border-border bg-background/50 p-3.5">
              <div className="space-y-0.5">
                <div className="text-xs font-bold">Offline-First Auto Sync</div>
                <div className="text-xs text-muted-foreground">
                  Queue mutations locally in SQLite when offline
                </div>
              </div>
              <Switch
                checked={offlineSync}
                onCheckedChange={(v) => {
                  setOfflineSync(v);
                  toast({
                    type: "info",
                    title: v ? "Auto-Sync Enabled" : "Auto-Sync Paused",
                    description: v
                      ? "Mutations will sync automatically on reconnect."
                      : "Mutations remain queued on device.",
                  });
                }}
              />
            </div>

            <label
              htmlFor="chk-mama"
              className="flex cursor-pointer items-center gap-3 rounded-xl border border-border bg-background/50 p-3.5 transition-colors hover:border-primary-hover/45"
            >
              <Checkbox
                id="chk-mama"
                checked={includeReport}
                onCheckedChange={(v) => setIncludeReport(Boolean(v))}
              />
              <div className="space-y-0.5">
                <div className="text-xs font-bold">
                  Include in Mother&apos;s Zero-Login Summary Report
                </div>
                <div className="text-xs text-muted-foreground">
                  Visible on elder-friendly tokenized WhatsApp link
                </div>
              </div>
            </label>

            <div className="space-y-2">
              <Label>Member Role (RadioGroup)</Label>
              <RadioGroup
                value={role}
                onValueChange={(v) => v && setRole(v)}
                className="grid grid-cols-1 gap-2.5 sm:grid-cols-3"
              >
                {[
                  { id: "elder", label: "Elder", sub: "Decision Maker" },
                  { id: "custodian", label: "Custodian", sub: "Holds Funds" },
                  { id: "funder", label: "Funder", sub: "Contributor" },
                ].map((item) => {
                  const active = role === item.id;
                  return (
                    <label
                      key={item.id}
                      htmlFor={`r-${item.id}`}
                      className={`flex cursor-pointer items-start gap-2.5 rounded-xl border p-3 transition-all ${
                        active
                          ? "border-primary bg-primary/10 shadow-2xs dark:border-primary-hover dark:bg-primary-deep/60"
                          : "border-border bg-background/50 hover:border-primary-hover/40"
                      }`}
                    >
                      <RadioGroupItem value={item.id} id={`r-${item.id}`} className="mt-0.5" />
                      <div className="min-w-0">
                        <div className="text-xs font-bold">{item.label}</div>
                        <div className="truncate text-[11px] text-muted-foreground">
                          {item.sub}
                        </div>
                      </div>
                    </label>
                  );
                })}
              </RadioGroup>
            </div>

            <div className="space-y-2.5 rounded-xl border border-border bg-background/50 p-3.5">
              <div className="flex items-center justify-between gap-2 text-xs">
                <Label>Monthly Allocation Cap (Slider)</Label>
                <span className="font-bold tabular-nums text-primary dark:text-secondary">
                  {pct}% &bull; RWF {capAmountRwf.toLocaleString("en-US")}
                </span>
              </div>
              <Slider
                value={budgetPct}
                onValueChange={(v) => setBudgetPct(Array.isArray(v) ? v : [v])}
                max={100}
                step={5}
              />
            </div>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
