"use client";

import * as React from "react";
import Link from "next/link";
import {
  ArrowRight,
  Check,
  Copy,
  Lock,
  Phone,
  ShieldCheck,
  Users,
} from "lucide-react";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Input } from "@/components/ui/input";
import { toast } from "@/components/ui/toast";
import { interpolate, type MarketingCopy } from "@/lib/i18n";
import { LionCrestMark } from "./brand-logo";

export type QuickStartIntent = "family" | "personal";

const COUNTRY_CODES = [
  { code: "+250", label: "RW (+250)" },
  { code: "+254", label: "KE (+254)" },
  { code: "+256", label: "UG (+256)" },
  { code: "+255", label: "TZ (+255)" },
  { code: "+257", label: "BI (+257)" },
  { code: "+1", label: "US/CA (+1)" },
  { code: "+44", label: "UK (+44)" },
  { code: "+33", label: "FR (+33)" },
  { code: "+32", label: "BE (+32)" },
] as const;

export function formatDigitsOnlyPhone(raw: string): string {
  const digits = raw.replace(/\D/g, "").slice(0, 12);
  if (digits.length <= 3) return digits;
  if (digits.length <= 6) return `${digits.slice(0, 3)} ${digits.slice(3)}`;
  if (digits.length <= 9) {
    return `${digits.slice(0, 3)} ${digits.slice(3, 6)} ${digits.slice(6)}`;
  }
  return `${digits.slice(0, 3)} ${digits.slice(3, 6)} ${digits.slice(6, 9)} ${digits.slice(9)}`;
}

export function deriveInviteCode(seed: string): string {
  const alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
  let hash = 2166136261;
  for (let i = 0; i < seed.length; i++) {
    hash ^= seed.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  let code = "";
  for (let i = 0; i < 4; i++) {
    const idx = Math.abs((hash >> (i * 5)) & 31) % alphabet.length;
    code += alphabet[idx];
  }
  return code;
}

function GoogleVectorMark() {
  return (
    <svg
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      <path
        d="M21.8 12.23C21.8 11.49 21.73 10.78 21.6 10.1H12V14.14H17.5C17.26 15.42 16.53 16.51 15.44 17.24V19.81H18.75C20.69 18.03 21.8 15.38 21.8 12.23Z"
        fill="var(--editorial-plum)"
      />
      <path
        d="M12 22.2C14.76 22.2 17.07 21.29 18.76 19.81L15.45 17.24C14.53 17.86 13.37 18.23 12 18.23C9.35 18.23 7.1 16.44 6.29 14.03H2.88V16.68C4.56 20.02 8.01 22.2 12 22.2Z"
        fill="var(--editorial-emerald)"
      />
      <path
        d="M6.29 14.03C6.08 13.41 5.96 12.75 5.96 12.06C5.96 11.37 6.08 10.71 6.29 10.09V7.44H2.88C2.18 8.83 1.78 10.4 1.78 12.06C1.78 13.72 2.18 15.29 2.88 16.68L6.29 14.03Z"
        fill="var(--editorial-gold)"
      />
      <path
        d="M12 5.89C13.5 5.89 14.85 6.41 15.91 7.42L18.84 4.49C17.06 2.83 14.75 1.92 12 1.92C8.01 1.92 4.56 4.1 2.88 7.44L6.29 10.09C7.1 7.68 9.35 5.89 12 5.89Z"
        fill="var(--editorial-coral)"
      />
    </svg>
  );
}

interface QuickStartModalProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  intent: QuickStartIntent;
  presetVaultName?: string;
  copy: MarketingCopy["modal"];
}

export function QuickStartModal({
  open,
  onOpenChange,
  intent,
  presetVaultName = "",
  copy,
}: QuickStartModalProps) {
  const [countryCode, setCountryCode] = React.useState<string>("+250");
  const [phoneInput, setPhoneInput] = React.useState<string>("");
  const [vaultName, setVaultName] = React.useState<string>(presetVaultName);
  const [error, setError] = React.useState<string | null>(null);
  const [stage, setStage] = React.useState<"form" | "ready-phone" | "ready-google">(
    "form"
  );
  const [copiedCode, setCopiedCode] = React.useState(false);

  const rawDigits = phoneInput.replace(/\D/g, "");
  const effectiveVault = vaultName.trim() || copy.default_vault_name;
  const fullPhone = `${countryCode} ${phoneInput.trim()}`;
  const inviteCode = deriveInviteCode(`${countryCode}${rawDigits}${effectiveVault}`);

  const handlePhoneSubmit = (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (rawDigits.length < 7) {
      setError(copy.phone_error);
      return;
    }
    setError(null);
    setStage("ready-phone");
    toast({
      type: "success",
      title: copy.toast_ready_title,
      description: interpolate(copy.ready_subtitle, {
        vault: effectiveVault,
        phone: fullPhone,
      }),
    });
  };

  const handleGoogleStart = () => {
    setError(null);
    setStage("ready-google");
    toast({
      type: "success",
      title: copy.toast_ready_title,
      description: interpolate(copy.ready_google_subtitle, {
        vault: effectiveVault,
      }),
    });
  };

  const handleCopyInviteCode = () => {
    void navigator.clipboard?.writeText(inviteCode);
    setCopiedCode(true);
    setTimeout(() => setCopiedCode(false), 1800);
    toast({
      type: "info",
      title: copy.copy_code_btn,
      description: interpolate(copy.toast_code_copied, { code: inviteCode }),
    });
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-w-md rounded-3xl border-[3px] border-editorial-ink bg-editorial-canvas p-6 text-editorial-ink shadow-[0_10px_0_0_var(--editorial-ink)] sm:p-7">
        <DialogHeader className="gap-2">
          <div className="flex items-center gap-2.5">
            <span className="inline-flex size-9 items-center justify-center rounded-xl border-2 border-editorial-ink bg-editorial-plum">
              <LionCrestMark size={26} />
            </span>
            <span className="inline-flex items-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-gold px-3 py-0.5 text-xs font-extrabold tracking-tight text-editorial-ink">
              {intent === "family" ? (
                <Users className="size-3.5" />
              ) : (
                <Lock className="size-3.5" />
              )}
              {intent === "family" ? copy.badge_family : copy.badge_personal}
            </span>
          </div>
          <DialogTitle className="font-display-condensed pt-1 text-2xl tracking-tight text-editorial-ink sm:text-3xl">
            {stage === "form" ? copy.title : copy.ready_title}
          </DialogTitle>
          <DialogDescription className="text-sm leading-relaxed text-editorial-ink/75">
            {stage === "form"
              ? copy.subtitle
              : stage === "ready-phone"
                ? interpolate(copy.ready_subtitle, {
                    vault: effectiveVault,
                    phone: fullPhone,
                  })
                : interpolate(copy.ready_google_subtitle, {
                    vault: effectiveVault,
                  })}
          </DialogDescription>
        </DialogHeader>

        {stage === "form" ? (
          <form onSubmit={handlePhoneSubmit} className="space-y-4">
            <div className="space-y-1.5">
              <label
                htmlFor="familion-phone-input"
                className="block text-xs font-bold tracking-wide text-editorial-ink uppercase"
              >
                {copy.phone_label}
              </label>
              <div className="flex items-stretch gap-2">
                <Select
                  value={countryCode}
                  onValueChange={(val) => {
                    if (val) setCountryCode(val);
                  }}
                >
                  <SelectTrigger
                    aria-label={copy.country_label}
                    className="h-11 w-32 shrink-0 rounded-xl border-2 border-editorial-ink bg-editorial-paper px-3 font-semibold text-editorial-ink tabular-nums"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent className="rounded-xl border-2 border-editorial-ink bg-editorial-paper text-editorial-ink">
                    {COUNTRY_CODES.map((c) => (
                      <SelectItem
                        key={c.code}
                        value={c.code}
                        className="font-semibold tabular-nums"
                      >
                        {c.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>

                <div className="relative flex-1">
                  <Phone className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-editorial-ink/50" />
                  <Input
                    id="familion-phone-input"
                    type="tel"
                    inputMode="numeric"
                    autoComplete="tel-national"
                    placeholder={copy.phone_placeholder}
                    value={phoneInput}
                    onChange={(e) => {
                      setPhoneInput(formatDigitsOnlyPhone(e.target.value));
                      if (error) setError(null);
                    }}
                    aria-invalid={Boolean(error)}
                    className="h-11 rounded-xl border-2 border-editorial-ink bg-editorial-paper pl-9 text-sm font-semibold text-editorial-ink tabular-nums placeholder:text-editorial-ink/40"
                  />
                </div>
              </div>
              {error ? (
                <p
                  role="alert"
                  className="text-xs font-semibold text-editorial-coral"
                >
                  {error}
                </p>
              ) : null}
            </div>

            <div className="space-y-1.5">
              <label
                htmlFor="familion-vault-input"
                className="block text-xs font-bold tracking-wide text-editorial-ink uppercase"
              >
                {copy.vault_name_label}
              </label>
              <Input
                id="familion-vault-input"
                type="text"
                placeholder={copy.vault_name_placeholder}
                value={vaultName}
                onChange={(e) => setVaultName(e.target.value)}
                className="h-11 rounded-xl border-2 border-editorial-ink bg-editorial-paper px-3.5 text-sm font-medium text-editorial-ink placeholder:text-editorial-ink/40"
              />
            </div>

            <button
              type="submit"
              className="editorial-pill-shadow inline-flex h-12 w-full cursor-pointer items-center justify-center gap-2 rounded-full border-2 border-editorial-ink bg-editorial-gold px-6 text-sm font-extrabold tracking-tight text-editorial-ink transition-all"
            >
              {copy.continue_btn}
              <ArrowRight className="size-4" />
            </button>

            <div className="relative flex items-center py-0.5">
              <div className="h-0.5 flex-1 bg-editorial-ink/12" />
              <span className="px-3 text-[11px] font-extrabold tracking-widest text-editorial-ink/55 uppercase">
                {copy.or_divider}
              </span>
              <div className="h-0.5 flex-1 bg-editorial-ink/12" />
            </div>

            <button
              type="button"
              onClick={handleGoogleStart}
              className="inline-flex h-11 w-full cursor-pointer items-center justify-center gap-2.5 rounded-full border-2 border-editorial-ink bg-editorial-paper px-5 text-sm font-bold text-editorial-ink transition-colors hover:bg-editorial-plum hover:text-editorial-paper"
            >
              <GoogleVectorMark />
              {copy.google_btn}
            </button>

            <p className="flex items-center justify-center gap-1.5 pt-1 text-center text-xs font-medium text-editorial-ink/65">
              <ShieldCheck className="size-3.5 shrink-0 text-editorial-plum" />
              {copy.privacy_note}
            </p>
          </form>
        ) : (
          <div className="space-y-4">
            <div className="rounded-2xl border-2 border-editorial-ink bg-editorial-aubergine p-4 text-editorial-paper">
              <div className="flex items-center justify-between gap-2">
                <span className="text-xs font-semibold text-editorial-paper/75">
                  {copy.invite_code_label}
                </span>
                <span className="inline-flex items-center gap-1 rounded-full bg-editorial-emerald/20 px-2.5 py-0.5 text-[11px] font-bold text-editorial-emerald">
                  <Check className="size-3" />
                  {effectiveVault}
                </span>
              </div>
              <div className="mt-3 flex items-center justify-between gap-3">
                <span className="font-display-condensed text-4xl tracking-widest text-editorial-gold tabular-nums">
                  {inviteCode}
                </span>
                <button
                  type="button"
                  onClick={handleCopyInviteCode}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-gold px-3.5 py-1.5 text-xs font-extrabold text-editorial-ink transition-transform hover:-translate-y-0.5"
                >
                  {copiedCode ? (
                    <Check className="size-3.5" />
                  ) : (
                    <Copy className="size-3.5" />
                  )}
                  {copy.copy_code_btn}
                </button>
              </div>
            </div>

            <div className="flex flex-col gap-2 sm:flex-row">
              <button
                type="button"
                onClick={() => setStage("form")}
                className="inline-flex h-11 flex-1 cursor-pointer items-center justify-center rounded-full border-2 border-editorial-ink bg-editorial-paper px-4 text-xs font-bold text-editorial-ink transition-colors hover:bg-editorial-ink/5"
              >
                {copy.edit_details_btn}
              </button>
              <Link
                href="/app"
                onClick={() => onOpenChange(false)}
                className="editorial-pill-shadow inline-flex h-11 flex-1 cursor-pointer items-center justify-center gap-1.5 rounded-full border-2 border-editorial-ink bg-editorial-gold px-5 text-xs font-extrabold text-editorial-ink transition-all"
              >
                {copy.open_web_app}
                <ArrowRight className="size-3.5" />
              </Link>
            </div>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
