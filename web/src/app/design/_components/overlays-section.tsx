"use client";

import * as React from "react";
import {
  AlertCircle,
  Archive,
  ChevronDown,
  Copy,
  FileDown,
  Info,
  Layers,
  PanelRightOpen,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/ui/alert-dialog";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import {
  HoverCard,
  HoverCardContent,
  HoverCardTrigger,
} from "@/components/ui/hover-card";
import { Input } from "@/components/ui/input";
import { Kbd } from "@/components/ui/kbd";
import { Label } from "@/components/ui/label";
import {
  Popover,
  PopoverContent,
  PopoverDescription,
  PopoverHeader,
  PopoverTitle,
  PopoverTrigger,
} from "@/components/ui/popover";
import { Progress } from "@/components/ui/progress";
import {
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@/components/ui/sheet";
import { toast } from "@/components/ui/toast";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip";

export function OverlaysSection() {
  const [dialogOpen, setDialogOpen] = React.useState(false);
  const [handoverAmount, setHandoverAmount] = React.useState("50000");

  return (
    <div className="space-y-6">
      {/* Alerts + Native shadcn Toast triggers */}
      <div className="grid grid-cols-1 gap-5 md:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Alert Banners</CardTitle>
            <CardDescription>Inline security, handover, and balance callouts</CardDescription>
          </CardHeader>
          <CardContent className="space-y-3">
            <Alert variant="gold">
              <Info className="size-4" />
              <AlertTitle>Zero-Login Report Active</AlertTitle>
              <AlertDescription>
                Personal scope wallets are strictly isolated by database RLS.
              </AlertDescription>
            </Alert>
            <Alert variant="destructive">
              <AlertCircle className="size-4" />
              <AlertTitle>Insufficient Custody Balance</AlertTitle>
              <AlertDescription>
                Cash in Hand wallet cannot drop below RWF 0.
              </AlertDescription>
            </Alert>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
            <div>
              <CardTitle>Native shadcn v4 Toast Stack</CardTitle>
              <CardDescription>Click any trigger to spawn stacked physics toasts</CardDescription>
            </div>
            <Badge variant="gold">Live Stack</Badge>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="flex flex-wrap gap-2.5">
              <Button
                size="sm"
                onClick={() =>
                  toast({
                    type: "success",
                    title: "Inflow Confirmed",
                    description: "RWF 120,000 received in Bank of Kigali.",
                  })
                }
              >
                Success Toast
              </Button>
              <Button
                size="sm"
                variant="gold"
                onClick={() =>
                  toast({
                    type: "warning",
                    title: "Handover Pending",
                    description: "Awaiting Mama Marie PIN confirmation.",
                  })
                }
              >
                Warning Toast
              </Button>
              <Button
                size="sm"
                variant="destructive"
                onClick={() =>
                  toast({
                    type: "error",
                    title: "Overdraft Blocked",
                    description: "Insufficient balance in Cash in Hand.",
                  })
                }
              >
                Error Toast
              </Button>
              <Button
                size="sm"
                variant="outline"
                onClick={() =>
                  toast({
                    type: "info",
                    title: "Offline Queue Saved",
                    description: "2 mutations persisted locally in SQLite.",
                  })
                }
              >
                Info Toast
              </Button>
            </div>
            <p className="text-xs text-muted-foreground">
              Hover over the bottom-right toast stack to fan out queued notifications or swipe to dismiss.
            </p>
          </CardContent>
        </Card>
      </div>

      {/* Dialog, AlertDialog, Sheet, Popover, DropdownMenu, HoverCard, Tooltip */}
      <Card>
        <CardHeader>
          <CardTitle>
            Dialog, AlertDialog, Sheet, Popover, DropdownMenu, HoverCard &amp; Tooltip
          </CardTitle>
          <CardDescription>
            Accessible floating layers &amp; modal surfaces powered by @ui-sdk/react
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-wrap items-center gap-3">
          {/* Dialog */}
          <Dialog open={dialogOpen} onOpenChange={setDialogOpen}>
            <DialogTrigger render={<Button variant="gold" />}>
              <Sparkles /> Open Dialog
            </DialogTrigger>
            <DialogContent>
              <DialogHeader>
                <DialogTitle>New Custody Handover</DialogTitle>
                <DialogDescription>
                  Transfer physical or mobile funds between custodians without changing family net worth.
                </DialogDescription>
              </DialogHeader>
              <div className="space-y-3">
                <div className="space-y-1.5">
                  <Label htmlFor="dlg-amt">Transfer Amount (Integer RWF)</Label>
                  <Input
                    id="dlg-amt"
                    type="number"
                    value={handoverAmount}
                    onChange={(e) => setHandoverAmount(e.target.value)}
                  />
                </div>
                <div className="rounded-xl border border-border bg-background/55 p-3 text-xs text-muted-foreground">
                  Source: <strong className="text-foreground">MTN MoMo (Jean)</strong> &rarr; Destination:{" "}
                  <strong className="text-foreground">Cash in Hand (Mama Marie)</strong>
                </div>
              </div>
              <DialogFooter>
                <Button variant="outline" onClick={() => setDialogOpen(false)}>
                  Cancel
                </Button>
                <Button
                  onClick={() => {
                    const parsed = Number.parseInt(handoverAmount, 10) || 0;
                    setDialogOpen(false);
                    toast({
                      type: "success",
                      title: "Custody Handover Recorded",
                      description: `RWF ${parsed.toLocaleString("en-US")} transferred to Mama Marie.`,
                    });
                  }}
                >
                  Confirm Handover
                </Button>
              </DialogFooter>
            </DialogContent>
          </Dialog>

          {/* AlertDialog */}
          <AlertDialog>
            <AlertDialogTrigger render={<Button variant="destructive" />}>
              <ShieldAlert /> Alert Dialog
            </AlertDialogTrigger>
            <AlertDialogContent>
              <AlertDialogHeader>
                <AlertDialogTitle>Revoke Mother&apos;s Report Link?</AlertDialogTitle>
                <AlertDialogDescription>
                  Existing WhatsApp report links will immediately stop working until a new magic token is issued.
                </AlertDialogDescription>
              </AlertDialogHeader>
              <AlertDialogFooter>
                <AlertDialogCancel>Cancel</AlertDialogCancel>
                <AlertDialogAction
                  variant="destructive"
                  onClick={() =>
                    toast({
                      type: "error",
                      title: "Report Token Revoked",
                      description: "Issued zero-login URL has been deactivated.",
                    })
                  }
                >
                  Revoke Token
                </AlertDialogAction>
              </AlertDialogFooter>
            </AlertDialogContent>
          </AlertDialog>

          {/* Sheet */}
          <Sheet>
            <SheetTrigger render={<Button variant="outline" />}>
              <PanelRightOpen /> Open Sheet Drawer
            </SheetTrigger>
            <SheetContent>
              <SheetHeader>
                <SheetTitle>Wallet Audit Trail</SheetTitle>
                <SheetDescription>
                  Signed custody events for Bank of Kigali — Family Vault.
                </SheetDescription>
              </SheetHeader>
              <div className="space-y-3 px-5 text-xs">
                <div className="space-y-1 rounded-xl border border-border bg-background/50 p-3.5">
                  <div className="flex items-center justify-between">
                    <span className="font-bold text-success">+RWF 250,000 Inflow</span>
                    <Badge variant="success">Synced</Badge>
                  </div>
                  <div className="text-muted-foreground">Diaspora Funder &bull; 2 mins ago</div>
                </div>
                <div className="space-y-1 rounded-xl border border-border bg-background/50 p-3.5">
                  <div className="flex items-center justify-between">
                    <span className="font-bold">RWF 85,000 Handover</span>
                    <Badge variant="gold">Custody</Badge>
                  </div>
                  <div className="text-muted-foreground">Jean to Mama Marie &bull; 18 mins ago</div>
                </div>
                <div className="space-y-1 rounded-xl border border-border bg-background/50 p-3.5">
                  <div className="flex items-center justify-between">
                    <span className="font-bold text-warning">-RWF 32,000 Expense</span>
                    <Badge variant="outline">Receipt</Badge>
                  </div>
                  <div className="text-muted-foreground">Kimironko Market &bull; 1 hr ago</div>
                </div>
              </div>
              <SheetFooter>
                <SheetClose render={<Button variant="outline" className="w-full" />}>
                  Close Audit Trail
                </SheetClose>
              </SheetFooter>
            </SheetContent>
          </Sheet>

          {/* Popover */}
          <Popover>
            <PopoverTrigger render={<Button variant="outline" />}>
              <Layers /> Open Popover
            </PopoverTrigger>
            <PopoverContent className="space-y-3">
              <PopoverHeader>
                <PopoverTitle>Custody Split Summary</PopoverTitle>
                <PopoverDescription>Live distribution across 3 active wallets</PopoverDescription>
              </PopoverHeader>
              <div className="space-y-2 text-xs">
                <div className="space-y-1">
                  <div className="flex justify-between font-medium">
                    <span>Bank of Kigali</span>
                    <span className="tabular-nums">62%</span>
                  </div>
                  <Progress value={62} />
                </div>
                <div className="space-y-1">
                  <div className="flex justify-between font-medium">
                    <span>MTN MoMo</span>
                    <span className="tabular-nums">24%</span>
                  </div>
                  <Progress value={24} />
                </div>
              </div>
            </PopoverContent>
          </Popover>

          {/* DropdownMenu */}
          <DropdownMenu>
            <DropdownMenuTrigger render={<Button variant="outline" />}>
              Actions Menu <ChevronDown />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
              <DropdownMenuLabel>Custody Actions</DropdownMenuLabel>
              <DropdownMenuSeparator />
              <DropdownMenuItem
                onClick={() => toast({ type: "info", title: "Exported Mother's Report (PDF)" })}
              >
                <FileDown /> Export Report (PDF)
                <DropdownMenuShortcut>Ctrl+P</DropdownMenuShortcut>
              </DropdownMenuItem>
              <DropdownMenuItem
                onClick={() => toast({ type: "success", title: "WhatsApp Magic Link Copied" })}
              >
                <Copy /> Copy WhatsApp Link
                <DropdownMenuShortcut>Ctrl+C</DropdownMenuShortcut>
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem
                variant="destructive"
                onClick={() => toast({ type: "warning", title: "Custody Wallet Archived" })}
              >
                <Archive /> Archive Wallet
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>

          {/* HoverCard */}
          <HoverCard>
            <HoverCardTrigger render={<Button variant="ghost" />}>
              Hover Custodian
            </HoverCardTrigger>
            <HoverCardContent className="space-y-2.5 text-xs">
              <div className="flex items-center gap-3">
                <Avatar size="sm">
                  <AvatarFallback>MM</AvatarFallback>
                </Avatar>
                <div>
                  <div className="font-bold">Mama Marie</div>
                  <div className="text-[11px] text-muted-foreground">Primary Family Elder</div>
                </div>
              </div>
              <p className="leading-relaxed text-muted-foreground">
                Holds <strong className="text-foreground">Cash in Hand</strong> custody wallet and receives weekly bilingual WhatsApp summaries.
              </p>
              <div className="flex items-center gap-1.5 text-[11px] font-semibold text-success">
                <ShieldCheck className="size-3.5" /> Zero-Login Verified
              </div>
            </HoverCardContent>
          </HoverCard>

          {/* Tooltip */}
          <Tooltip>
            <TooltipTrigger render={<Button variant="ghost" />}>
              Hover Tooltip
            </TooltipTrigger>
            <TooltipContent>
              <span>RLS isolates PERSONAL wallets</span>
              <Kbd>RLS</Kbd>
            </TooltipContent>
          </Tooltip>
        </CardContent>
      </Card>
    </div>
  );
}
