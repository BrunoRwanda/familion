export type LandingActIndex = 0 | 1 | 2 | 3 | 4;

export interface SceneTimelineFrame {
  progress: number;
  actIndex: LandingActIndex;
  bagScale: number;
  bagBulge: number;
  bagMouthOpen: number;
  bagX: number;
  bagY: number;
  bagRotationY: number;
  giantStackReveal: number;
  giantStackScale: number;
  billOutflow: number;
  handoverPhase: number;
  scopeSplit: number;
  returnVortex: number;
  custodyOrbsOpacity: number;
  shieldOpacity: number;
  cameraX: number;
  cameraY: number;
  cameraZ: number;
  /** Whole integer Rwandan Francs currently held inside the bag */
  bagBalanceRwf: number;
  /** Whole integer Rwandan Francs actively deployed in wallets / projects */
  activeFlowRwf: number;
}

function clamp01(value: number): number {
  if (value <= 0) return 0;
  if (value >= 1) return 1;
  return value;
}

function smoothstep(edge0: number, edge1: number, x: number): number {
  const t = clamp01((x - edge0) / (edge1 - edge0));
  return t * t * (3 - 2 * t);
}

function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

export function getActIndexForProgress(progress: number): LandingActIndex {
  const p = clamp01(progress);
  if (p < 0.18) return 0;
  if (p < 0.38) return 1;
  if (p < 0.58) return 2;
  if (p < 0.76) return 3;
  return 4;
}

/**
 * Pure deterministic scroll choreography for the Familion 3D RWF Money Bag.
 *
 * - Act 0 (0.00 - 0.18): Hero bag packed with RWF bills & orbiting round crimson forms.
 * - Act 1 (0.18 - 0.38): Bills leave the bag and dock into 3 rounded custody pods.
 * - Act 2 (0.38 - 0.58): Bills arc smoothly between pods (handovers) & orbit as expenses.
 * - Act 3 (0.58 - 0.76): Frosted Personal Dome shields private bills from the Family Bag.
 * - Act 4 (0.76 - 1.00): Contributions surge back; the bag swells BIG with huge 5,000 FRW stacks.
 */
export function evaluateScrollTimeline(
  rawProgress: number,
  isMobile = false,
): SceneTimelineFrame {
  const p = clamp01(rawProgress);
  const actIndex = getActIndexForProgress(p);

  // Outflow rises in Act 1, stays high through Act 2-3, pulls back cleanly in Act 4
  const outflowRise = smoothstep(0.1, 0.34, p);
  const returnVortex = smoothstep(0.74, 0.96, p);
  const billOutflow = clamp01(outflowRise * (1 - returnVortex));

  const handoverPhase = smoothstep(0.36, 0.52, p) * (1 - smoothstep(0.68, 0.82, p));
  const scopeSplit = smoothstep(0.56, 0.68, p) * (1 - smoothstep(0.76, 0.88, p));

  const custodyOrbsOpacity = clamp01(
    smoothstep(0.14, 0.28, p) * (1 - smoothstep(0.76, 0.92, p)),
  );
  const shieldOpacity = scopeSplit;

  // Bag gently cinches as bills leave, then swells dramatically BIG in Act 4!
  const midDip = billOutflow * 0.14;
  const finaleGrow = returnVortex * 0.44;
  const bagScale = (isMobile ? 0.82 : 1.0) * (1.0 - midDip + finaleGrow);

  // Vertex cloth bulge & mouth flare
  const bagBulge = clamp01(0.36 - billOutflow * 0.24 + returnVortex * 0.82);
  const bagMouthOpen = clamp01(0.28 + billOutflow * 0.28 + returnVortex * 0.72);

  // Giant 5,000 FRW crown inside the bag: visible in hero, dips slightly during spend, towers BIG in finale
  const giantStackReveal = clamp01(0.35 - billOutflow * 0.28 + returnVortex * 0.95);
  const giantStackScale = 0.78 - billOutflow * 0.34 + returnVortex * 0.86;

  // Horizontal framing: leaves breathing room for minimal left/right captions on desktop
  const desktopShift =
    lerp(1.05, 0.0, smoothstep(0.08, 0.28, p)) +
    lerp(0.0, 0.85, scopeSplit) -
    lerp(0.0, 0.15, returnVortex);
  const bagX = isMobile ? 0 : desktopShift;
  const bagY = isMobile ? 0.35 - returnVortex * 0.25 : -0.15 - returnVortex * 0.12;
  const bagRotationY = p * Math.PI * 1.45;

  // Smooth cinematic camera orbit & dolly
  const cameraX = isMobile ? 0 : Math.sin(p * Math.PI * 1.2) * 0.7;
  const cameraY = lerp(0.55, 0.95, smoothstep(0.15, 0.55, p)) - returnVortex * 0.22;
  const cameraZ = (isMobile ? 8.1 : 6.75) + billOutflow * 0.75 - returnVortex * 0.65;

  // Integer Rwandan Francs HUD balance (whole integer francs only, zero float money drift)
  const INITIAL_POOL_RWF = 2_500_000;
  const DISTRIBUTED_PEAK_RWF = 1_450_000;
  const POOLED_GROWTH_RWF = 2_350_000;

  const distributedRwf = Math.round((DISTRIBUTED_PEAK_RWF * billOutflow) / 5_000) * 5_000;
  const pooledBonusRwf = Math.round((POOLED_GROWTH_RWF * returnVortex) / 5_000) * 5_000;
  const bagBalanceRwf = INITIAL_POOL_RWF - distributedRwf + pooledBonusRwf;

  return {
    progress: p,
    actIndex,
    bagScale,
    bagBulge,
    bagMouthOpen,
    bagX,
    bagY,
    bagRotationY,
    giantStackReveal,
    giantStackScale,
    billOutflow,
    handoverPhase,
    scopeSplit,
    returnVortex,
    custodyOrbsOpacity,
    shieldOpacity,
    cameraX,
    cameraY,
    cameraZ,
    bagBalanceRwf,
    activeFlowRwf: distributedRwf,
  };
}

export function formatRwf(amount: number): string {
  const safeInt = Math.trunc(amount);
  return `${safeInt.toLocaleString("en-US")} RWF`;
}
