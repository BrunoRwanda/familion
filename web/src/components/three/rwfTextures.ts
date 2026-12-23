import * as THREE from "three";
import { BRAND_CSS } from "./palette";

export type RwfDenomination = 5000 | 2000 | 1000 | 500;
export type RwfCoinDenomination = 100 | 50;

export interface RwfTextureBundle {
  notes: Record<RwfDenomination, THREE.CanvasTexture>;
  coins: Record<RwfCoinDenomination, { map: THREE.CanvasTexture; bumpMap: THREE.CanvasTexture }>;
  bagLeatherBump: THREE.CanvasTexture;
  bagSeal: THREE.CanvasTexture;
  floorHalo: THREE.CanvasTexture;
  dispose: () => void;
}

interface NoteStyle {
  label: string;
  base: string;
  edge: string;
  accent: string;
  ink: string;
  motif: string;
}

const NOTE_STYLES: Record<RwfDenomination, NoteStyle> = {
  5000: {
    label: "5,000",
    base: BRAND_CSS.primaryDeep,
    edge: BRAND_CSS.primary,
    accent: BRAND_CSS.primaryHover,
    ink: BRAND_CSS.lightSurface,
    motif: BRAND_CSS.lightCanvas,
  },
  2000: {
    label: "2,000",
    base: BRAND_CSS.darkSurface,
    edge: BRAND_CSS.primaryPressed,
    accent: BRAND_CSS.primaryHover,
    ink: BRAND_CSS.lightSurface,
    motif: BRAND_CSS.lightBorder,
  },
  1000: {
    label: "1,000",
    base: BRAND_CSS.lightCanvas,
    edge: BRAND_CSS.primaryPressed,
    accent: BRAND_CSS.primary,
    ink: BRAND_CSS.darkCanvas,
    motif: BRAND_CSS.primaryDeep,
  },
  500: {
    label: "500",
    base: BRAND_CSS.warning,
    edge: BRAND_CSS.primaryDeep,
    accent: BRAND_CSS.lightSurface,
    ink: BRAND_CSS.lightSurface,
    motif: BRAND_CSS.lightCanvas,
  },
};

function drawImigongoStrip(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  width: number,
  height: number,
  color: string,
): void {
  ctx.save();
  ctx.strokeStyle = color;
  ctx.lineWidth = 2.5;
  ctx.globalAlpha = 0.34;
  const step = 22;
  for (let row = y; row < y + height; row += step) {
    ctx.beginPath();
    ctx.moveTo(x, row + step * 0.5);
    ctx.lineTo(x + width * 0.5, row);
    ctx.lineTo(x + width, row + step * 0.5);
    ctx.lineTo(x + width * 0.5, row + step);
    ctx.closePath();
    ctx.stroke();
  }
  ctx.restore();
}

function createNoteTexture(denom: RwfDenomination): THREE.CanvasTexture {
  const width = 512;
  const height = 256;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");

  if (ctx) {
    const style = NOTE_STYLES[denom];

    // Base banknote paper gradient
    const bg = ctx.createLinearGradient(0, 0, width, height);
    bg.addColorStop(0, style.base);
    bg.addColorStop(0.55, style.edge);
    bg.addColorStop(1, style.base);
    ctx.fillStyle = bg;
    ctx.fillRect(0, 0, width, height);

    // Subtle guilloche circular waves
    ctx.save();
    ctx.strokeStyle = style.motif;
    ctx.globalAlpha = 0.14;
    ctx.lineWidth = 2;
    for (let r = 34; r <= 130; r += 16) {
      ctx.beginPath();
      ctx.arc(width * 0.5, height * 0.5, r, 0, Math.PI * 2);
      ctx.stroke();
    }
    ctx.restore();

    // Rwandan Imigongo inspired geometric border bands
    drawImigongoStrip(ctx, 16, 18, 36, height - 36, style.motif);
    drawImigongoStrip(ctx, width - 52, 18, 36, height - 36, style.motif);

    // Outer crisp double frame
    ctx.strokeStyle = style.ink;
    ctx.globalAlpha = 0.65;
    ctx.lineWidth = 3;
    ctx.strokeRect(10, 10, width - 20, height - 20);
    ctx.globalAlpha = 0.25;
    ctx.lineWidth = 1.5;
    ctx.strokeRect(18, 18, width - 36, height - 36);
    ctx.globalAlpha = 1;

    // Vertical holographic crimson stripe
    const strip = ctx.createLinearGradient(width * 0.72, 0, width * 0.77, height);
    strip.addColorStop(0, "rgba(255,255,255,0.05)");
    strip.addColorStop(0.5, "rgba(255,255,255,0.38)");
    strip.addColorStop(1, "rgba(255,255,255,0.08)");
    ctx.fillStyle = strip;
    ctx.fillRect(width * 0.72, 12, 20, height - 24);

    // Central circular medallion
    ctx.save();
    ctx.beginPath();
    ctx.arc(width * 0.5, height * 0.5, 58, 0, Math.PI * 2);
    ctx.fillStyle = style.base;
    ctx.globalAlpha = 0.85;
    ctx.fill();
    ctx.lineWidth = 3;
    ctx.strokeStyle = style.accent;
    ctx.globalAlpha = 0.9;
    ctx.stroke();
    ctx.restore();

    // Central denomination + RWF mark
    ctx.fillStyle = style.ink;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font = "900 34px system-ui, -apple-system, sans-serif";
    ctx.fillText(style.label, width * 0.5, height * 0.46);
    ctx.font = "700 16px system-ui, -apple-system, sans-serif";
    ctx.globalAlpha = 0.9;
    ctx.fillText("FRW • RWF", width * 0.5, height * 0.62);

    // Corner numerals
    ctx.globalAlpha = 0.95;
    ctx.font = "900 30px system-ui, -apple-system, sans-serif";
    ctx.textAlign = "left";
    ctx.fillText(style.label, 64, 48);
    ctx.textAlign = "right";
    ctx.fillText(style.label, width - 64, height - 44);

    // Top micro-title
    ctx.font = "700 13px system-ui, -apple-system, sans-serif";
    ctx.textAlign = "center";
    ctx.globalAlpha = 0.78;
    ctx.fillText("AMAFARANGA Y'U RWANDA • RWANDA FRANC", width * 0.5, 36);
  }

  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.anisotropy = 4;
  texture.needsUpdate = true;
  return texture;
}

function createCoinTextures(denom: RwfCoinDenomination): {
  map: THREE.CanvasTexture;
  bumpMap: THREE.CanvasTexture;
} {
  const size = 256;
  const colorCanvas = document.createElement("canvas");
  colorCanvas.width = size;
  colorCanvas.height = size;
  const cCtx = colorCanvas.getContext("2d");

  const bumpCanvas = document.createElement("canvas");
  bumpCanvas.width = size;
  bumpCanvas.height = size;
  const bCtx = bumpCanvas.getContext("2d");

  const cx = size * 0.5;
  const cy = size * 0.5;

  if (cCtx) {
    // Bimetallic outer ring
    cCtx.fillStyle = denom === 100 ? BRAND_CSS.lightBorder : BRAND_CSS.warning;
    cCtx.fillRect(0, 0, size, size);

    // Inner core disc
    cCtx.beginPath();
    cCtx.arc(cx, cy, size * 0.36, 0, Math.PI * 2);
    cCtx.fillStyle = denom === 100 ? BRAND_CSS.warning : BRAND_CSS.lightCanvas;
    cCtx.fill();

    // Inner rim highlight
    cCtx.beginPath();
    cCtx.arc(cx, cy, size * 0.44, 0, Math.PI * 2);
    cCtx.strokeStyle = BRAND_CSS.lightSurface;
    cCtx.lineWidth = 6;
    cCtx.stroke();

    // Text
    cCtx.fillStyle = BRAND_CSS.darkCanvas;
    cCtx.textAlign = "center";
    cCtx.textBaseline = "middle";
    cCtx.font = "900 72px system-ui, sans-serif";
    cCtx.fillText(String(denom), cx, cy - 10);
    cCtx.font = "800 26px system-ui, sans-serif";
    cCtx.fillText("FRW", cx, cy + 44);
  }

  if (bCtx) {
    bCtx.fillStyle = "#505050";
    bCtx.fillRect(0, 0, size, size);

    bCtx.beginPath();
    bCtx.arc(cx, cy, size * 0.44, 0, Math.PI * 2);
    bCtx.strokeStyle = "#ffffff";
    bCtx.lineWidth = 10;
    bCtx.stroke();

    bCtx.fillStyle = "#f2f2f2";
    bCtx.textAlign = "center";
    bCtx.textBaseline = "middle";
    bCtx.font = "900 72px system-ui, sans-serif";
    bCtx.fillText(String(denom), cx, cy - 10);
    bCtx.font = "800 26px system-ui, sans-serif";
    bCtx.fillText("FRW", cx, cy + 44);
  }

  const map = new THREE.CanvasTexture(colorCanvas);
  map.colorSpace = THREE.SRGBColorSpace;
  map.anisotropy = 4;

  const bumpMap = new THREE.CanvasTexture(bumpCanvas);
  bumpMap.anisotropy = 4;

  return { map, bumpMap };
}

function createLeatherBumpTexture(): THREE.CanvasTexture {
  const size = 256;
  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext("2d");

  if (ctx) {
    ctx.fillStyle = "#808080";
    ctx.fillRect(0, 0, size, size);
    // Subtle pebble grain for tactile crimson leather bag
    for (let i = 0; i < 1800; i += 1) {
      const x = (i * 73) % size;
      const y = (i * 137 + Math.floor(i / 24) * 19) % size;
      const r = 1.4 + (i % 3) * 0.8;
      const shade = 112 + (i % 40);
      ctx.fillStyle = `rgb(${shade},${shade},${shade})`;
      ctx.beginPath();
      ctx.arc(x, y, r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  const texture = new THREE.CanvasTexture(canvas);
  texture.wrapS = THREE.RepeatWrapping;
  texture.wrapT = THREE.RepeatWrapping;
  texture.repeat.set(4, 3);
  return texture;
}

function createBagSealTexture(): THREE.CanvasTexture {
  const size = 256;
  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext("2d");
  const cx = size * 0.5;
  const cy = size * 0.5;

  if (ctx) {
    ctx.clearRect(0, 0, size, size);

    ctx.beginPath();
    ctx.arc(cx, cy, 118, 0, Math.PI * 2);
    ctx.fillStyle = BRAND_CSS.primaryDeep;
    ctx.fill();

    ctx.beginPath();
    ctx.arc(cx, cy, 108, 0, Math.PI * 2);
    ctx.strokeStyle = BRAND_CSS.lightSurface;
    ctx.lineWidth = 6;
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(cx, cy, 92, 0, Math.PI * 2);
    ctx.strokeStyle = BRAND_CSS.primaryHover;
    ctx.lineWidth = 3;
    ctx.stroke();

    ctx.fillStyle = BRAND_CSS.lightSurface;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font = "900 58px system-ui, sans-serif";
    ctx.fillText("RWF", cx, cy - 6);
    ctx.font = "700 18px system-ui, sans-serif";
    ctx.fillStyle = BRAND_CSS.lightCanvas;
    ctx.fillText("FAMILION", cx, cy + 44);
  }

  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.anisotropy = 4;
  return texture;
}

function createFloorHaloTexture(): THREE.CanvasTexture {
  const size = 512;
  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext("2d");
  const cx = size * 0.5;
  const cy = size * 0.5;

  if (ctx) {
    const grad = ctx.createRadialGradient(cx, cy, 20, cx, cy, 250);
    grad.addColorStop(0, "rgba(186, 24, 27, 0.42)");
    grad.addColorStop(0.52, "rgba(229, 56, 59, 0.14)");
    grad.addColorStop(1, "rgba(186, 24, 27, 0)");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, size, size);

    // Crisp concentric round rings
    ctx.strokeStyle = "rgba(229, 56, 59, 0.52)";
    ctx.lineWidth = 2;
    for (const radius of [128, 174, 218]) {
      ctx.beginPath();
      ctx.arc(cx, cy, radius, 0, Math.PI * 2);
      ctx.stroke();
    }

    // Round dot halo
    ctx.fillStyle = "rgba(229, 56, 59, 0.6)";
    const dots = 36;
    for (let i = 0; i < dots; i += 1) {
      const angle = (i / dots) * Math.PI * 2;
      const x = cx + Math.cos(angle) * 196;
      const y = cy + Math.sin(angle) * 196;
      ctx.beginPath();
      ctx.arc(x, y, 3.2, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

export function createRwfTextureBundle(): RwfTextureBundle {
  const notes: Record<RwfDenomination, THREE.CanvasTexture> = {
    5000: createNoteTexture(5000),
    2000: createNoteTexture(2000),
    1000: createNoteTexture(1000),
    500: createNoteTexture(500),
  };

  const coins: Record<
    RwfCoinDenomination,
    { map: THREE.CanvasTexture; bumpMap: THREE.CanvasTexture }
  > = {
    100: createCoinTextures(100),
    50: createCoinTextures(50),
  };

  const bagLeatherBump = createLeatherBumpTexture();
  const bagSeal = createBagSealTexture();
  const floorHalo = createFloorHaloTexture();

  return {
    notes,
    coins,
    bagLeatherBump,
    bagSeal,
    floorHalo,
    dispose: () => {
      Object.values(notes).forEach((tex) => tex.dispose());
      Object.values(coins).forEach((coin) => {
        coin.map.dispose();
        coin.bumpMap.dispose();
      });
      bagLeatherBump.dispose();
      bagSeal.dispose();
      floorHalo.dispose();
    },
  };
}
