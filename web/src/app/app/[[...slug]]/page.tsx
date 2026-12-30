"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  AlertTriangle,
  ArrowLeft,
  Loader2,
  RefreshCw,
  Terminal,
} from "lucide-react";
import { LionCrestMark } from "@/components/marketing/brand-logo";

interface RuntimeBuildInfo {
  version: string;
  js: string;
  wasm: string;
  wasmBytes: number;
  builtAt: string;
}

interface WasmModule {
  default: (opts: { module_or_path: BufferSource }) => Promise<unknown>;
  run: (dark?: boolean) => Promise<void> | void;
}

type LoadState =
  | { kind: "loading"; progress: number; stage: string }
  | { kind: "ready" }
  | { kind: "unsupported"; reason: string }
  | { kind: "not-built" }
  | { kind: "error"; message: string };

let appLoaded = false;
let appLoadingPromise: Promise<void> | null = null;
const capturedLogs: string[] = [];

function recordDiagnostic(entry: string) {
  const line = `[${new Date().toISOString()}] ${entry}`;
  capturedLogs.push(line);
  if (capturedLogs.length > 100) {
    capturedLogs.shift();
  }
}

function hasGraphicsSupport(): boolean {
  if (typeof navigator !== "undefined" && "gpu" in navigator) {
    return true;
  }
  if (typeof document !== "undefined") {
    const testCanvas = document.createElement("canvas");
    return Boolean(testCanvas.getContext("webgl2"));
  }
  return false;
}

async function fetchWasmWithProgress(
  url: string,
  expectedBytes: number,
  onProgress: (pct: number) => void
): Promise<Uint8Array<ArrayBuffer>> {
  const res = await fetch(url, { cache: "no-store" });
  if (!res.ok) {
    throw new Error(
      `Failed to fetch WASM binary (${res.status} ${res.statusText})`
    );
  }

  const headerLength = Number(res.headers.get("content-length") || 0);
  const totalBytes = headerLength > 0 ? headerLength : expectedBytes;

  if (!res.body) {
    const buf = await res.arrayBuffer();
    onProgress(100);
    return new Uint8Array(buf);
  }

  const reader = res.body.getReader();
  const chunks: Uint8Array[] = [];
  let received = 0;

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    if (value) {
      chunks.push(value);
      received += value.byteLength;
      if (totalBytes > 0) {
        onProgress(Math.min(99, Math.round((received / totalBytes) * 100)));
      }
    }
  }

  const combined = new Uint8Array(new ArrayBuffer(received));
  let offset = 0;
  for (const chunk of chunks) {
    combined.set(chunk, offset);
    offset += chunk.byteLength;
  }
  onProgress(100);
  return combined;
}

export default function GpuiAppPage() {
  const [state, setState] = useState<LoadState>(() =>
    appLoaded
      ? { kind: "ready" }
      : {
          kind: "loading",
          progress: 0,
          stage: "Checking graphics support...",
        }
  );
  const [showDiagnostics, setShowDiagnostics] = useState(false);
  const [diagnostics, setDiagnostics] = useState<string[]>([]);

  useEffect(() => {
    const origConsoleError = console.error;
    console.error = (...args: unknown[]) => {
      const joined = args.map(String).join(" ");
      recordDiagnostic(`console.error: ${joined}`);
      setDiagnostics([...capturedLogs]);
      if (joined.includes("can't render at a zero size")) {
        return;
      }
      origConsoleError(...args);
    };

    const onWindowError = (event: ErrorEvent) => {
      recordDiagnostic(`error: ${event.message}`);
      setDiagnostics([...capturedLogs]);
    };

    const onUnhandledRejection = (event: PromiseRejectionEvent) => {
      recordDiagnostic(`unhandledrejection: ${String(event.reason)}`);
      setDiagnostics([...capturedLogs]);
    };

    window.addEventListener("error", onWindowError);
    window.addEventListener("unhandledrejection", onUnhandledRejection);

    const prevHtmlOverflow = document.documentElement.style.overflow;
    const prevBodyOverflow = document.body.style.overflow;
    document.documentElement.style.overflow = "hidden";
    document.body.style.overflow = "hidden";

    const syncVisualViewport = () => {
      const vv = window.visualViewport;
      const h = vv ? Math.round(vv.height) : window.innerHeight;
      if (h > 0) {
        document.documentElement.style.setProperty(
          "--app-viewport-height",
          `${h}px`
        );
      }
      if (vv && vv.offsetTop > 0) {
        window.scrollTo(0, 0);
      }
      window.dispatchEvent(new Event("resize"));
    };

    syncVisualViewport();
    window.visualViewport?.addEventListener("resize", syncVisualViewport);
    window.visualViewport?.addEventListener("scroll", syncVisualViewport);

    let active = true;

    async function boot() {
      if (appLoaded) {
        if (active) setState({ kind: "ready" });
        return;
      }

      if (!hasGraphicsSupport()) {
        if (active) {
          setState({
            kind: "unsupported",
            reason:
              "Your browser does not support WebGPU or WebGL2 required to render Familion.",
          });
        }
        return;
      }

      if (!appLoadingPromise) {
        appLoadingPromise = (async () => {
          const basePath = "/runtime";
          const buildRes = await fetch(`${basePath}/build.json`, {
            cache: "no-store",
          });
          if (!buildRes.ok) {
            throw Object.assign(new Error("Runtime build.json not found"), {
              code: "NOT_BUILT",
            });
          }

          const buildInfo = (await buildRes.json()) as RuntimeBuildInfo;
          if (!buildInfo.js || !buildInfo.wasm) {
            throw Object.assign(new Error("Invalid runtime build.json"), {
              code: "NOT_BUILT",
            });
          }

          if (active) {
            setState({
              kind: "loading",
              progress: 2,
              stage: "Downloading WebAssembly runtime...",
            });
          }

          const bytes = await fetchWasmWithProgress(
            `${basePath}/${buildInfo.wasm}`,
            buildInfo.wasmBytes,
            (pct) => {
              if (active) {
                setState({
                  kind: "loading",
                  progress: pct,
                  stage: `Downloading WebAssembly runtime (${pct}%)...`,
                });
              }
            }
          );

          if (active) {
            setState({
              kind: "loading",
              progress: 100,
              stage: "Starting Familion...",
            });
          }

          const jsUrl = `${basePath}/${buildInfo.js}`;
          const wasmModule = (await import(
            /* webpackIgnore: true */ /* @vite-ignore */ jsUrl
          )) as WasmModule;

          await wasmModule.default({ module_or_path: bytes });
          await new Promise<void>((resolve) =>
            requestAnimationFrame(() => resolve())
          );
          const isDark = document.documentElement.classList.contains("dark");
          await wasmModule.run(isDark);
          appLoaded = true;
          requestAnimationFrame(() => {
            window.dispatchEvent(new Event("resize"));
          });
        })();
      }

      try {
        await appLoadingPromise;
        if (active) {
          setState({ kind: "ready" });
        }
      } catch (err: unknown) {
        appLoadingPromise = null;
        const code = (err as { code?: string } | null)?.code;
        if (code === "NOT_BUILT") {
          if (active) setState({ kind: "not-built" });
          return;
        }
        const message = err instanceof Error ? err.message : String(err);
        recordDiagnostic(`boot failed: ${message}`);
        if (active) {
          setDiagnostics([...capturedLogs]);
          setState({ kind: "error", message });
        }
      }
    }

    boot();

    return () => {
      active = false;
      console.error = origConsoleError;
      window.removeEventListener("error", onWindowError);
      window.removeEventListener("unhandledrejection", onUnhandledRejection);
      window.visualViewport?.removeEventListener("resize", syncVisualViewport);
      window.visualViewport?.removeEventListener("scroll", syncVisualViewport);
      document.documentElement.style.removeProperty("--app-viewport-height");
      document.documentElement.style.overflow = prevHtmlOverflow;
      document.body.style.overflow = prevBodyOverflow;
    };
  }, []);

  if (state.kind === "ready") {
    return null;
  }

  return (
    <div className="pointer-events-none fixed inset-0 z-20 overflow-hidden select-none">
      {state.kind === "loading" && (
        <div className="pointer-events-auto absolute inset-0 z-10 flex flex-col items-center justify-center bg-editorial-ink p-6 text-editorial-paper">
          <div className="flex w-full max-w-sm flex-col items-center gap-6">
            <LionCrestMark size={56} />
            <div className="w-full space-y-2.5">
              <div className="flex items-center justify-between text-xs text-editorial-paper/75">
                <span className="inline-flex items-center gap-2">
                  <Loader2 className="size-3.5 animate-spin text-editorial-gold" />
                  <span>{state.stage}</span>
                </span>
                <span className="font-mono tabular-nums">
                  {state.progress}%
                </span>
              </div>
              <div className="h-2 w-full overflow-hidden rounded-full bg-editorial-aubergine">
                <div
                  className="h-full rounded-full bg-editorial-gold transition-all duration-150"
                  style={{ width: `${state.progress}%` }}
                />
              </div>
            </div>
          </div>
        </div>
      )}

      {state.kind === "unsupported" && (
        <div className="pointer-events-auto absolute inset-0 z-20 flex items-center justify-center bg-editorial-ink p-6 text-editorial-paper">
          <div className="editorial-hairline-dark w-full max-w-md space-y-4 rounded-2xl bg-editorial-aubergine p-6 text-center">
            <AlertTriangle className="mx-auto size-8 text-editorial-coral" />
            <h1 className="font-heading text-lg font-bold">
              Browser Graphics Unsupported
            </h1>
            <p className="text-sm text-editorial-paper/75">{state.reason}</p>
            <div className="flex justify-center gap-3 pt-2">
              <Link
                href="/"
                className="inline-flex items-center gap-2 rounded-full bg-editorial-gold px-5 py-2.5 text-sm font-bold text-editorial-ink transition-opacity hover:opacity-90"
              >
                <ArrowLeft className="size-4" />
                <span>Back to Home</span>
              </Link>
            </div>
          </div>
        </div>
      )}

      {state.kind === "not-built" && (
        <div className="pointer-events-auto absolute inset-0 z-20 flex items-center justify-center bg-editorial-ink p-6 text-editorial-paper">
          <div className="editorial-hairline-dark w-full max-w-md space-y-4 rounded-2xl bg-editorial-aubergine p-6 text-center">
            <AlertTriangle className="mx-auto size-8 text-editorial-gold" />
            <h1 className="font-heading text-lg font-bold">
              Web App Not Built
            </h1>
            <p className="text-sm text-editorial-paper/75">
              The WebAssembly runtime has not been built yet. Run{" "}
              <code className="rounded bg-editorial-ink px-1.5 py-0.5 font-mono text-xs text-editorial-gold">
                scripts/build-web.ps1
              </code>{" "}
              (or{" "}
              <code className="rounded bg-editorial-ink px-1.5 py-0.5 font-mono text-xs text-editorial-gold">
                scripts/build-web.sh
              </code>
              ) first.
            </p>
            <div className="flex justify-center gap-3 pt-2">
              <Link
                href="/"
                className="inline-flex items-center gap-2 rounded-full bg-editorial-gold px-5 py-2.5 text-sm font-bold text-editorial-ink transition-opacity hover:opacity-90"
              >
                <ArrowLeft className="size-4" />
                <span>Back to Home</span>
              </Link>
            </div>
          </div>
        </div>
      )}

      {state.kind === "error" && (
        <div className="pointer-events-auto absolute inset-0 z-20 flex items-center justify-center bg-editorial-ink p-6 text-editorial-paper">
          <div className="w-full max-w-lg space-y-4 rounded-2xl border border-editorial-coral/40 bg-editorial-aubergine p-6">
            <div className="flex items-center gap-3">
              <AlertTriangle className="size-6 shrink-0 text-editorial-coral" />
              <h1 className="font-heading text-lg font-bold">
                Application Error
              </h1>
            </div>
            <p className="font-mono text-sm break-words text-editorial-paper/90">
              {state.message}
            </p>
            <div className="flex flex-wrap items-center gap-3 pt-1">
              <button
                type="button"
                onClick={() => window.location.reload()}
                className="inline-flex cursor-pointer items-center gap-2 rounded-full bg-editorial-gold px-4 py-2 text-sm font-bold text-editorial-ink transition-opacity hover:opacity-90"
              >
                <RefreshCw className="size-4" />
                <span>Retry</span>
              </button>
              <Link
                href="/"
                className="inline-flex items-center gap-2 rounded-full border border-white/15 bg-editorial-plum px-4 py-2 text-sm font-semibold text-editorial-paper transition-colors hover:bg-editorial-violet"
              >
                <ArrowLeft className="size-4" />
                <span>Back to Home</span>
              </Link>
              <button
                type="button"
                onClick={() => setShowDiagnostics((v) => !v)}
                className="ml-auto inline-flex cursor-pointer items-center gap-1.5 rounded-md px-3 py-2 text-xs text-editorial-paper/70 transition-colors hover:text-editorial-paper"
              >
                <Terminal className="size-3.5" />
                <span>Diagnostics</span>
              </button>
            </div>
            {showDiagnostics && diagnostics.length > 0 && (
              <pre className="max-h-48 overflow-auto rounded-xl bg-editorial-ink p-3 font-mono text-[11px] text-editorial-paper/75">
                {diagnostics.join("\n")}
              </pre>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
