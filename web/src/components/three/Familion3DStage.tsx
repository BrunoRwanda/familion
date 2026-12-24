"use client";

import React, { useCallback, useEffect, useState } from "react";
import dynamic from "next/dynamic";
import type { StageHudSnapshot } from "./Familion3DCanvas";
import type { ShowcaseSelection } from "./currencyInspector";

const Familion3DCanvas = dynamic(() => import("./Familion3DCanvas"), {
  ssr: false,
});

interface Familion3DStageProps {
  scrollProgressRef: React.RefObject<number>;
  showcaseSelection: ShowcaseSelection;
  flipCount: number;
  onHudChange: (snapshot: StageHudSnapshot) => void;
}

function RoundedFallbackStage() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 flex items-center justify-center overflow-hidden"
    >
      {/* Concentric crimson round halo rings */}
      <div className="relative flex items-center justify-center">
        <div className="size-[420px] rounded-full border border-primary/20 bg-radial from-primary/15 via-primary/5 to-transparent sm:size-[580px]" />
        <div className="absolute size-[300px] rounded-full border border-primary/30 sm:size-[410px]" />
        <div className="absolute size-[185px] rounded-full bg-gradient-to-b from-[#e5383b] via-[#ba181b] to-[#660708] shadow-[0_24px_80px_rgba(186,24,27,0.45)] flex flex-col items-center justify-center text-white sm:size-[230px]">
          <span className="font-archivo text-3xl font-black tracking-tight sm:text-4xl">RWF</span>
          <span className="text-[11px] font-semibold uppercase tracking-[0.22em] text-white/80">
            Familion
          </span>
        </div>
        <div className="absolute -top-6 -right-4 size-12 rounded-full bg-[#e5383b]/80 blur-[1px]" />
        <div className="absolute -bottom-8 -left-6 size-16 rounded-full bg-[#660708]/75" />
        <div className="absolute top-12 -left-16 size-7 rounded-full bg-[#ba181b]/70" />
      </div>
    </div>
  );
}

export function Familion3DStage({
  scrollProgressRef,
  showcaseSelection,
  flipCount,
  onHudChange,
}: Familion3DStageProps) {
  const [canRender3D, setCanRender3D] = useState(false);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReducedMotion) {
      setCanRender3D(false);
      return;
    }

    try {
      const probe = document.createElement("canvas");
      const gl = probe.getContext("webgl2") ?? probe.getContext("webgl");
      setCanRender3D(Boolean(gl));
    } catch {
      setCanRender3D(false);
    }
  }, []);

  const handleFailed = useCallback(() => {
    setFailed(true);
  }, []);

  if (!canRender3D || failed) {
    return <RoundedFallbackStage />;
  }

  return (
    <>
      {/* Soft radial crimson depth aura behind the WebGL stage */}
      <div
        aria-hidden="true"
        className="pointer-events-none fixed inset-0 z-0 bg-[radial-gradient(circle_at_60%_45%,rgba(186,24,27,0.16),transparent_58%)] dark:bg-[radial-gradient(circle_at_60%_45%,rgba(229,56,59,0.2),transparent_58%)]"
      />
      <Familion3DCanvas
        scrollProgressRef={scrollProgressRef}
        showcaseSelection={showcaseSelection}
        flipCount={flipCount}
        onHudChange={onHudChange}
        onWebglFailed={handleFailed}
      />
    </>
  );
}
