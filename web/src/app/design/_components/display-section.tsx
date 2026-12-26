"use client";

import * as React from "react";
import {
  ArrowRight,
  ChevronsUpDown,
  FolderOpen,
  Plus,
  ShieldCheck,
  TrendingUp,
  Wallet,
} from "lucide-react";
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/components/ui/accordion";
import {
  Avatar,
  AvatarBadge,
  AvatarFallback,
  AvatarGroup,
  AvatarGroupCount,
  AvatarImage,
} from "@/components/ui/avatar";
import { Badge } from "@/components/ui/badge";
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/components/ui/empty";
import {
  Pagination,
  PaginationContent,
  PaginationItem,
  PaginationLink,
  PaginationNext,
  PaginationPrevious,
} from "@/components/ui/pagination";
import { Progress } from "@/components/ui/progress";
import { Separator } from "@/components/ui/separator";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { toast } from "@/components/ui/toast";

const LEDGER_PAGES = [
  [
    {
      id: "tx-1",
      actor: "Diaspora Funder",
      target: null,
      wallet: "Bank of Kigali",
      kind: "Inflow" as const,
      badge: "success" as const,
      amount: "+RWF 250,000",
      tone: "text-success",
    },
    {
      id: "tx-2",
      actor: "Jean",
      target: "Mama",
      wallet: "MoMo to Cash",
      kind: "Handover" as const,
      badge: "gold" as const,
      amount: "RWF 85,000",
      tone: "text-foreground",
    },
    {
      id: "tx-3",
      actor: "Mama Marie",
      target: null,
      wallet: "Cash in Hand",
      kind: "Expense" as const,
      badge: "warning" as const,
      amount: "-RWF 32,000",
      tone: "text-warning",
    },
  ],
  [
    {
      id: "tx-4",
      actor: "Uncle Patrick",
      target: null,
      wallet: "Bank of Kigali",
      kind: "Inflow" as const,
      badge: "success" as const,
      amount: "+RWF 180,000",
      tone: "text-success",
    },
    {
      id: "tx-5",
      actor: "Jean Custodian",
      target: null,
      wallet: "MTN MoMo",
      kind: "Expense" as const,
      badge: "warning" as const,
      amount: "-RWF 45,000",
      tone: "text-warning",
    },
    {
      id: "tx-6",
      actor: "Bank Vault",
      target: "Jean",
      wallet: "BK to MoMo",
      kind: "Handover" as const,
      badge: "gold" as const,
      amount: "RWF 120,000",
      tone: "text-foreground",
    },
  ],
] as const;

export function DisplaySection({ scope }: { scope: "FAMILY" | "PERSONAL" }) {
  const [openDetails, setOpenDetails] = React.useState(true);
  const [page, setPage] = React.useState<1 | 2>(1);
  const [goalRaised, setGoalRaised] = React.useState(150_000);
  const goalTarget = 200_000;
  const goalPct = Math.min(100, Math.trunc((goalRaised * 100) / goalTarget));

  const rows = LEDGER_PAGES[page - 1];

  return (
    <div className="space-y-6" id="wallets">
      {/* Breadcrumb + Badges + Avatars + Separator + Interactive Progress */}
      <Card>
        <CardHeader>
          <CardTitle>Breadcrumb, Avatar, Badge, Progress &amp; Separator</CardTitle>
          <CardDescription>
            Navigation hierarchy, custodian identity stack, and live project goal bar
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-5">
          <Breadcrumb>
            <BreadcrumbList>
              <BreadcrumbItem>
                <BreadcrumbLink href="#top">Familion</BreadcrumbLink>
              </BreadcrumbItem>
              <BreadcrumbSeparator />
              <BreadcrumbItem>
                <BreadcrumbLink href="#wallets">{scope} Ledger</BreadcrumbLink>
              </BreadcrumbItem>
              <BreadcrumbSeparator />
              <BreadcrumbItem>
                <BreadcrumbPage className="font-semibold">Custody Wallets</BreadcrumbPage>
              </BreadcrumbItem>
            </BreadcrumbList>
          </Breadcrumb>

          <Separator />

          <div className="flex flex-wrap items-center justify-between gap-4">
            <div className="flex items-center gap-3.5">
              <AvatarGroup>
                <Avatar>
                  <AvatarImage src="/branding/logo.png" alt="Familion" />
                  <AvatarFallback>FM</AvatarFallback>
                  <AvatarBadge />
                </Avatar>
                <Avatar>
                  <AvatarFallback>MM</AvatarFallback>
                </Avatar>
                <Avatar>
                  <AvatarFallback>JK</AvatarFallback>
                </Avatar>
                <AvatarGroupCount>+2</AvatarGroupCount>
              </AvatarGroup>
              <div className="text-xs">
                <div className="font-bold">Active {scope === "FAMILY" ? "Family Custodians" : "Private Vault"}</div>
                <div className="text-muted-foreground">
                  {scope === "FAMILY"
                    ? "Mama Marie, Jean, Diaspora Funder"
                    : "Strictly isolated personal custody"}
                </div>
              </div>
            </div>

            <div className="flex flex-wrap gap-2">
              <Badge>Primary</Badge>
              <Badge variant="gold">Royal Gold</Badge>
              <Badge variant="success">Synced</Badge>
              <Badge variant="warning">Pending</Badge>
              <Badge variant="destructive">Blocked</Badge>
              <Badge variant="outline">Outline</Badge>
            </div>
          </div>

          <div className="space-y-2.5 rounded-xl border border-border bg-background/50 p-4">
            <div className="flex flex-wrap items-center justify-between gap-2 text-xs tabular-nums">
              <div>
                <span className="font-bold">Mutuelle de Sante 2026 Goal</span>
                <span className="ml-2 text-muted-foreground">
                  RWF {goalRaised.toLocaleString("en-US")} / {goalTarget.toLocaleString("en-US")} ({goalPct}%)
                </span>
              </div>
              <Button
                size="xs"
                variant={goalRaised >= goalTarget ? "outline" : "gold"}
                onClick={() => {
                  const next = goalRaised >= goalTarget ? 150_000 : Math.min(goalTarget, goalRaised + 25_000);
                  setGoalRaised(next);
                  toast({
                    type: next >= goalTarget ? "success" : "info",
                    title:
                      next >= goalTarget
                        ? "Goal 100% Funded"
                        : "Added +RWF 25,000 Contribution",
                    description: `Project balance: RWF ${next.toLocaleString("en-US")}`,
                  });
                }}
              >
                <Plus />
                {goalRaised >= goalTarget ? "Reset Demo" : "+RWF 25,000"}
              </Button>
            </div>
            <Progress value={goalPct} />
          </div>
        </CardContent>
      </Card>

      {/* Signature Vault Hero Card + Table & Pagination */}
      <div className="grid grid-cols-1 gap-5 lg:grid-cols-3">
        <Card className="relative justify-between overflow-hidden border-primary-hover/40 bg-gradient-to-br from-primary-deep via-primary-deep to-primary-pressed text-white shadow-[inset_0_1px_0_0_rgba(255,255,255,0.14),0_18px_40px_-14px_rgba(54,41,88,0.85)]">
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -top-16 -right-16 size-44 rounded-full opacity-25"
            style={{
              background: "radial-gradient(circle, #ffc607 0%, transparent 70%)",
            }}
          />
          <CardHeader className="flex flex-row items-center justify-between">
            <Badge className="border-secondary/45 bg-secondary/18 font-bold text-secondary">
              {scope} VAULT
            </Badge>
            <div className="flex size-9 items-center justify-center rounded-xl border border-white/15 bg-white/10">
              <Wallet className="size-4.5 text-secondary" />
            </div>
          </CardHeader>

          <CardContent className="space-y-4">
            <div className="space-y-1">
              <p className="text-xs font-medium text-white/75">
                {scope === "FAMILY"
                  ? "Bank of Kigali — Pooled Family Vault"
                  : "Personal Reserve — Private Custody"}
              </p>
              <p className="text-3xl font-black tracking-tight tabular-nums">
                {scope === "FAMILY" ? "RWF 1,840,000" : "RWF 610,000"}
              </p>
            </div>

            <div className="grid grid-cols-3 gap-2 rounded-xl border border-white/12 bg-black/22 p-2.5 text-[11px]">
              <div>
                <div className="text-white/60">Bank</div>
                <div className="font-bold tabular-nums">62%</div>
              </div>
              <div>
                <div className="text-white/60">MoMo</div>
                <div className="font-bold tabular-nums">24%</div>
              </div>
              <div>
                <div className="text-white/60">Cash</div>
                <div className="font-bold tabular-nums">14%</div>
              </div>
            </div>
          </CardContent>

          <CardFooter className="justify-between border-white/12 bg-black/28 text-xs text-white/85">
            <span className="inline-flex items-center gap-1.5 font-medium">
              <ShieldCheck className="size-3.5 text-secondary" />
              {scope === "FAMILY" ? "Custodian: Mama Marie" : "Owner: Verified Self"}
            </span>
            <span className="inline-flex items-center gap-1 font-bold text-success tabular-nums">
              <TrendingUp className="size-3.5" /> +12.4%
            </span>
          </CardFooter>
        </Card>

        <Card className="lg:col-span-2">
          <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
            <div>
              <CardTitle>Table &amp; Pagination</CardTitle>
              <CardDescription>
                Recent custody ledger entries (integer RWF arithmetic &bull; Page {page} of 2)
              </CardDescription>
            </div>
            <Badge variant="outline">{scope} LEDGER</Badge>
          </CardHeader>
          <CardContent className="space-y-4">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Actor</TableHead>
                  <TableHead>Custody Wallet</TableHead>
                  <TableHead>Type</TableHead>
                  <TableHead className="text-right">Amount</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {rows.map((row) => (
                  <TableRow key={row.id}>
                    <TableCell className="font-semibold">
                      {row.actor}
                      {row.target && (
                        <>
                          {" "}
                          <ArrowRight className="mx-0.5 inline size-3.5 text-secondary" />{" "}
                          {row.target}
                        </>
                      )}
                    </TableCell>
                    <TableCell className="text-muted-foreground">{row.wallet}</TableCell>
                    <TableCell>
                      <Badge variant={row.badge}>{row.kind}</Badge>
                    </TableCell>
                    <TableCell className={`text-right font-bold tabular-nums ${row.tone}`}>
                      {row.amount}
                    </TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>

            <Pagination>
              <PaginationContent>
                <PaginationItem>
                  <PaginationPrevious
                    href="#wallets"
                    onClick={(e) => {
                      e.preventDefault();
                      setPage(1);
                    }}
                  />
                </PaginationItem>
                <PaginationItem>
                  <PaginationLink
                    href="#wallets"
                    isActive={page === 1}
                    onClick={(e) => {
                      e.preventDefault();
                      setPage(1);
                    }}
                  >
                    1
                  </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                  <PaginationLink
                    href="#wallets"
                    isActive={page === 2}
                    onClick={(e) => {
                      e.preventDefault();
                      setPage(2);
                    }}
                  >
                    2
                  </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                  <PaginationNext
                    href="#wallets"
                    onClick={(e) => {
                      e.preventDefault();
                      setPage(2);
                    }}
                  />
                </PaginationItem>
              </PaginationContent>
            </Pagination>
          </CardContent>
        </Card>
      </div>

      {/* Accordion, Collapsible, Skeleton, Empty */}
      <div className="grid grid-cols-1 gap-5 md:grid-cols-3">
        <Card>
          <CardHeader>
            <CardTitle>Accordion</CardTitle>
            <CardDescription>Expandable custody policy &amp; FAQ items</CardDescription>
          </CardHeader>
          <CardContent>
            <Accordion defaultValue={["item-1"]}>
              <AccordionItem value="item-1">
                <AccordionTrigger>What is a Custody Handover?</AccordionTrigger>
                <AccordionContent>
                  Moving physical cash or MoMo between family custodians without changing total family net worth.
                </AccordionContent>
              </AccordionItem>
              <AccordionItem value="item-2">
                <AccordionTrigger>How does Mother&apos;s Report work?</AccordionTrigger>
                <AccordionContent>
                  A zero-login, tokenized read-only summary formatted in Kinyarwanda or English and shareable via WhatsApp.
                </AccordionContent>
              </AccordionItem>
              <AccordionItem value="item-3">
                <AccordionTrigger>Is Personal Scope private?</AccordionTrigger>
                <AccordionContent>
                  Yes. PostgreSQL Row-Level Security guarantees personal wallets never appear in family reports.
                </AccordionContent>
              </AccordionItem>
            </Accordion>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Collapsible &amp; Skeleton</CardTitle>
            <CardDescription>Progressive disclosure &amp; shimmer loading</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <Collapsible open={openDetails} onOpenChange={setOpenDetails} className="space-y-2">
              <div className="flex items-center justify-between rounded-xl border border-border bg-background/50 px-3.5 py-2">
                <span className="text-xs font-bold">3 Synced Custody Wallets</span>
                <CollapsibleTrigger render={<Button variant="ghost" size="icon-xs" />}>
                  <ChevronsUpDown className="size-4" />
                </CollapsibleTrigger>
              </div>
              <CollapsibleContent className="space-y-1.5 text-xs">
                <div className="flex items-center justify-between rounded-lg border border-border/75 bg-background/35 px-3 py-2">
                  <span className="font-medium">Bank of Kigali</span>
                  <span className="font-bold tabular-nums">RWF 1,140,800</span>
                </div>
                <div className="flex items-center justify-between rounded-lg border border-border/75 bg-background/35 px-3 py-2">
                  <span className="font-medium">MTN MoMo</span>
                  <span className="font-bold tabular-nums">RWF 441,600</span>
                </div>
                <div className="flex items-center justify-between rounded-lg border border-border/75 bg-background/35 px-3 py-2">
                  <span className="font-medium">Cash in Hand</span>
                  <span className="font-bold tabular-nums">RWF 257,600</span>
                </div>
              </CollapsibleContent>
            </Collapsible>

            <Separator />

            <div className="flex items-center gap-3 rounded-xl border border-border/60 bg-background/35 p-3">
              <Skeleton className="size-10 rounded-full" />
              <div className="flex-1 space-y-2">
                <Skeleton className="h-3 w-3/4" />
                <Skeleton className="h-2.5 w-1/2" />
              </div>
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Empty State</CardTitle>
            <CardDescription>Zero-data ledger placeholder</CardDescription>
          </CardHeader>
          <CardContent>
            <Empty className="py-7">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <FolderOpen />
                </EmptyMedia>
                <EmptyTitle>No Pending Loans</EmptyTitle>
                <EmptyDescription>
                  All family loan repayments are settled for this cycle.
                </EmptyDescription>
              </EmptyHeader>
            </Empty>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
