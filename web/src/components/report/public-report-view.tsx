"use client";

import * as React from "react";
import Link from "next/link";
import { useParams } from "next/navigation";
import {
  ArrowDownLeft,
  ArrowUpRight,
  Check,
  Copy,
  FolderKanban,
  Globe,
  HandCoins,
  Printer,
  ShieldCheck,
  Wallet,
} from "lucide-react";
import { LionCrestMark } from "@/components/marketing/brand-logo";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { getCommonCopy, getReportCopy, interpolate, type Locale } from "@/lib/i18n";

interface CustodianWalletSummary {
  custodian_id?: string | null;
  wallet_name: string;
  channel: string;
  balance: string | number;
  currency: string;
}

interface ReportProject {
  id: string;
  name: string;
  allocated_amount: string | number;
  target_amount: string | number;
}

interface ReportLoan {
  id: string;
  party_name: string;
  direction: string;
  remaining_amount?: string | number;
  principal_amount: string | number;
}

interface MothersReportPayload {
  period_start: string;
  period_end: string;
  opening_balance: string | number;
  total_income: string | number;
  total_expenses: string | number;
  closing_balance: string | number;
  expenses_by_category: Record<string, string | number>;
  custodian_balances: CustodianWalletSummary[];
  active_projects: ReportProject[];
  open_loans: ReportLoan[];
}

interface SummaryReportResponse {
  report: MothersReportPayload;
  whatsapp_summary: string;
}

function formatRwf(value: string | number): string {
  const num = typeof value === "number" ? value : Number.parseFloat(String(value));
  if (!Number.isFinite(num)) return "0";
  return Math.round(num).toLocaleString("en-US");
}

function formatChannelLabel(raw: string): string {
  switch (raw.trim().toLowerCase()) {
    case "mobile_money":
    case "mtn_momo":
      return "MTN MoMo";
    case "airtel_money":
      return "Airtel Money";
    case "cash_in_hand":
    case "cash":
      return "Cash in Hand";
    case "bank":
    case "bank_account":
      return "Bank Account";
    default:
      return raw.replace(/_/g, " ");
  }
}

function formatDateRange(startIso: string, endIso: string): { start: string; end: string } {
  return {
    start: startIso.slice(0, 10),
    end: endIso.slice(0, 10),
  };
}

function resolveApiBaseUrl(): string {
  const fromEnv =
    process.env.NEXT_PUBLIC_API_URL || process.env.FAMILION_API_URL || "";
  if (fromEnv.trim()) {
    return fromEnv.trim().replace(/\/+$/, "").replace(/\/api\/v1$/, "");
  }
  if (typeof window !== "undefined") {
    const { hostname } = window.location;
    if (hostname === "localhost" || hostname === "127.0.0.1") {
      return "http://127.0.0.1:4455";
    }
  }
  return "https://familion-khsh.onrender.com";
}

export function PublicReportView() {
  const params = useParams<{ token: string }>();
  const token = typeof params?.token === "string" ? params.token : "";

  const [locale, setLocale] = React.useState<Locale>("en");
  const [data, setData] = React.useState<SummaryReportResponse | null>(null);
  const [loading, setLoading] = React.useState(true);
  const [errorMsg, setErrorMsg] = React.useState<string | null>(null);
  const [copied, setCopied] = React.useState(false);

  const reportCopy = React.useMemo(() => getReportCopy(locale), [locale]);
  const commonCopy = React.useMemo(() => getCommonCopy(locale), [locale]);

  React.useEffect(() => {
    if (!token) {
      setLoading(false);
      setErrorMsg("Invalid report token.");
      return;
    }

    let cancelled = false;
    setLoading(true);
    setErrorMsg(null);

    const apiBase = resolveApiBaseUrl();
    fetch(`${apiBase}/api/v1/reports/shared/${encodeURIComponent(token)}`, {
      headers: {
        Accept: "application/json",
        "Accept-Language": locale,
      },
    })
      .then(async (res) => {
        if (!res.ok) {
          const errBody = await res.json().catch(() => null);
          const msg =
            errBody?.message || errBody?.error || `HTTP ${res.status}`;
          throw new Error(msg);
        }
        return (await res.json()) as SummaryReportResponse;
      })
      .then((json) => {
        if (!cancelled) {
          setData(json);
          setLoading(false);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setErrorMsg(err instanceof Error ? err.message : commonCopy.error);
          setLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [token, locale, commonCopy.error]);

  const handleCopySummary = async () => {
    if (!data?.whatsapp_summary) return;
    try {
      await navigator.clipboard.writeText(data.whatsapp_summary);
      setCopied(true);
      setTimeout(() => setCopied(false), 2500);
    } catch {
      // Clipboard blocked in non-secure contexts
    }
  };

  return (
    <div className="min-h-screen bg-[#120D1E] text-[#F4F2F8] print:min-h-0 print:bg-white print:text-[#111827]">
      <header className="border-b border-white/10 bg-[#181229]/90 backdrop-blur print:border-neutral-300 print:bg-white print:backdrop-blur-none">
        <div className="mx-auto flex max-w-4xl items-center justify-between gap-3 px-4 py-3.5 sm:px-6 print:px-0 print:py-3">
          <Link href="/" className="flex items-center gap-2.5">
            <LionCrestMark size={30} />
            <span className="text-base font-bold tracking-tight text-white print:text-[#111827]">
              {commonCopy.app_name}
            </span>
          </Link>

          <div className="flex items-center gap-2 print:hidden">
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => setLocale((prev) => (prev === "en" ? "rw" : "en"))}
              className="border-white/15 bg-white/5 text-white hover:bg-white/10"
            >
              <Globe className="size-4" />
              <span>{locale === "en" ? "Kinyarwanda" : "English"}</span>
            </Button>
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => window.print()}
              className="hidden border-white/15 bg-white/5 text-white hover:bg-white/10 sm:inline-flex"
            >
              <Printer className="size-4" />
              <span>{reportCopy.download_pdf}</span>
            </Button>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-4xl px-4 py-6 sm:px-6 sm:py-8 print:px-0 print:py-4">
        {loading ? (
          <div className="space-y-4">
            <Skeleton className="h-36 w-full rounded-2xl bg-white/10" />
            <div className="grid gap-4 sm:grid-cols-3">
              <Skeleton className="h-24 rounded-2xl bg-white/10" />
              <Skeleton className="h-24 rounded-2xl bg-white/10" />
              <Skeleton className="h-24 rounded-2xl bg-white/10" />
            </div>
            <Skeleton className="h-52 w-full rounded-2xl bg-white/10" />
          </div>
        ) : errorMsg || !data ? (
          <Card className="border-white/10 bg-[#1D1631] text-white">
            <CardContent className="flex flex-col items-center gap-4 py-12 text-center">
              <ShieldCheck className="size-10 text-[#FFC607]" />
              <div className="space-y-1">
                <h1 className="text-lg font-semibold">
                  {reportCopy.mothers_report_title}
                </h1>
                <p className="text-sm text-[#B3ACC4]">
                  {errorMsg || commonCopy.error}
                </p>
              </div>
              <Link
                href="/"
                className="inline-flex h-10 items-center rounded-xl bg-[#FFC607] px-5 text-sm font-semibold text-[#18131F]"
              >
                {commonCopy.app_name}
              </Link>
            </CardContent>
          </Card>
        ) : (
          <div className="space-y-6 print:space-y-4">
            {/* Hero Summary */}
            <section className="rounded-2xl bg-[#FFC607] p-6 text-[#18131F] shadow-lg print:break-inside-avoid print:border-2 print:border-[#18131F] print:bg-white print:p-5 print:text-[#111827] print:shadow-none">
              <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="space-y-1">
                  <p className="text-xs font-semibold uppercase tracking-wider text-[#18131F]/70 print:text-neutral-600">
                    {reportCopy.mothers_report_title}
                  </p>
                  <p className="text-3xl font-extrabold tabular-nums sm:text-4xl">
                    {formatRwf(data.report.closing_balance)}{" "}
                    <span className="text-lg font-bold">RWF</span>
                  </p>
                  <p className="text-xs font-medium text-[#18131F]/75 print:text-neutral-600">
                    {interpolate(
                      reportCopy.period,
                      formatDateRange(
                        data.report.period_start,
                        data.report.period_end
                      )
                    )}
                  </p>
                </div>

                <Button
                  type="button"
                  size="sm"
                  onClick={handleCopySummary}
                  className="bg-[#18131F] text-white hover:bg-[#18131F]/90 print:hidden"
                >
                  {copied ? (
                    <Check className="size-4" />
                  ) : (
                    <Copy className="size-4" />
                  )}
                  <span>{copied ? commonCopy.copied : reportCopy.copy_preview}</span>
                </Button>
              </div>
            </section>

            {/* Opening / Income / Expenses */}
            <section className="grid gap-4 sm:grid-cols-3 print:grid-cols-3 print:gap-3">
              <Card className="border-white/10 bg-[#1D1631] text-white print:break-inside-avoid print:border-neutral-300 print:bg-white print:text-[#111827] print:shadow-none">
                <CardContent className="p-5 print:p-4">
                  <p className="text-xs text-[#B3ACC4] print:text-neutral-600">
                    {reportCopy.opening_balance}
                  </p>
                  <p className="mt-1.5 text-xl font-bold tabular-nums">
                    {formatRwf(data.report.opening_balance)} RWF
                  </p>
                </CardContent>
              </Card>

              <Card className="border-white/10 bg-[#1D1631] text-white print:break-inside-avoid print:border-neutral-300 print:bg-white print:text-[#111827] print:shadow-none">
                <CardContent className="p-5 print:p-4">
                  <div className="flex items-center justify-between">
                    <p className="text-xs text-[#B3ACC4] print:text-neutral-600">
                      {reportCopy.total_income}
                    </p>
                    <ArrowDownLeft className="size-4 text-[#34D399] print:text-[#047857]" />
                  </div>
                  <p className="mt-1.5 text-xl font-bold tabular-nums text-[#34D399] print:text-[#047857]">
                    +{formatRwf(data.report.total_income)} RWF
                  </p>
                </CardContent>
              </Card>

              <Card className="border-white/10 bg-[#1D1631] text-white print:break-inside-avoid print:border-neutral-300 print:bg-white print:text-[#111827] print:shadow-none">
                <CardContent className="p-5 print:p-4">
                  <div className="flex items-center justify-between">
                    <p className="text-xs text-[#B3ACC4] print:text-neutral-600">
                      {reportCopy.total_expenses}
                    </p>
                    <ArrowUpRight className="size-4 text-[#F87171] print:text-[#B91C1C]" />
                  </div>
                  <p className="mt-1.5 text-xl font-bold tabular-nums text-[#F87171] print:text-[#B91C1C]">
                    -{formatRwf(data.report.total_expenses)} RWF
                  </p>
                </CardContent>
              </Card>
            </section>

            {/* Where Funds Are Held */}
            {data.report.custodian_balances.length > 0 && (
              <Card className="border-white/10 bg-[#1D1631] text-white print:break-inside-avoid print:border-neutral-300 print:bg-white print:text-[#111827] print:shadow-none">
                <CardHeader className="pb-3">
                  <CardTitle className="flex items-center gap-2 text-base">
                    <Wallet className="size-4 text-[#FFC607] print:text-[#362958]" />
                    <span>{reportCopy.where_funds_held}</span>
                  </CardTitle>
                </CardHeader>
                <CardContent className="divide-y divide-white/10 print:divide-neutral-200">
                  {data.report.custodian_balances.map((w, idx) => (
                    <div
                      key={`${w.wallet_name}-${idx}`}
                      className="flex items-center justify-between py-3 first:pt-0 last:pb-0"
                    >
                      <div>
                        <p className="text-sm font-medium">{w.wallet_name}</p>
                        <p className="text-xs text-[#B3ACC4] print:text-neutral-600">
                          {formatChannelLabel(w.channel)}
                        </p>
                      </div>
                      <p className="text-sm font-semibold tabular-nums">
                        {formatRwf(w.balance)} {w.currency || "RWF"}
                      </p>
                    </div>
                  ))}
                </CardContent>
              </Card>
            )}

            {/* Active Family Projects */}
            {data.report.active_projects.length > 0 && (
              <Card className="border-white/10 bg-[#1D1631] text-white print:break-inside-avoid print:border-neutral-300 print:bg-white print:text-[#111827] print:shadow-none">
                <CardHeader className="pb-3">
                  <CardTitle className="flex items-center gap-2 text-base">
                    <FolderKanban className="size-4 text-[#A78BFA] print:text-[#362958]" />
                    <span>{reportCopy.active_projects}</span>
                  </CardTitle>
                </CardHeader>
                <CardContent className="divide-y divide-white/10 print:divide-neutral-200">
                  {data.report.active_projects.map((p) => (
                    <div
                      key={p.id}
                      className="flex items-center justify-between py-3 first:pt-0 last:pb-0"
                    >
                      <p className="text-sm font-medium">{p.name}</p>
                      <p className="text-sm font-semibold tabular-nums text-[#B3ACC4] print:text-neutral-600">
                        <span className="text-white print:text-[#111827]">
                          {formatRwf(p.allocated_amount)}
                        </span>{" "}
                        / {formatRwf(p.target_amount)} RWF
                      </p>
                    </div>
                  ))}
                </CardContent>
              </Card>
            )}

            {/* Open Loans */}
            {data.report.open_loans.length > 0 && (
              <Card className="border-white/10 bg-[#1D1631] text-white print:break-inside-avoid print:border-neutral-300 print:bg-white print:text-[#111827] print:shadow-none">
                <CardHeader className="pb-3">
                  <CardTitle className="flex items-center gap-2 text-base">
                    <HandCoins className="size-4 text-[#F87171] print:text-[#B91C1C]" />
                    <span>{reportCopy.loans_summary}</span>
                  </CardTitle>
                </CardHeader>
                <CardContent className="divide-y divide-white/10 print:divide-neutral-200">
                  {data.report.open_loans.map((loan) => (
                    <div
                      key={loan.id}
                      className="flex items-center justify-between py-3 first:pt-0 last:pb-0"
                    >
                      <p className="text-sm font-medium">{loan.party_name}</p>
                      <p className="text-sm font-semibold tabular-nums">
                        {formatRwf(
                          loan.remaining_amount ?? loan.principal_amount
                        )}{" "}
                        RWF
                      </p>
                    </div>
                  ))}
                </CardContent>
              </Card>
            )}

            <p className="pt-2 text-center text-xs text-[#B3ACC4] print:text-neutral-600">
              {reportCopy.internal_handovers_note} · {reportCopy.footer_tagline}
            </p>
          </div>
        )}
      </main>
    </div>
  );
}
