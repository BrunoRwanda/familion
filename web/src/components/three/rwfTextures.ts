import * as THREE from "three";

export type RwfDenomination = 5000 | 2000 | 1000 | 500;
export type RwfInspectableCurrency = RwfDenomination | 100;

export interface RwfNoteTextureSet {
  front: THREE.Texture;
  back: THREE.Texture;
  bumpFront: THREE.CanvasTexture;
  bumpBack: THREE.CanvasTexture;
  stackSide: THREE.CanvasTexture;
  edgeColor: number;
}

export interface RwfCoinTextureSet {
  front: THREE.Texture;
  back: THREE.Texture;
  bumpFront: THREE.CanvasTexture;
  bumpBack: THREE.CanvasTexture;
  edgeMap: THREE.CanvasTexture;
  edgeBump: THREE.CanvasTexture;
}

export interface BurlapTextureSet {
  map: THREE.CanvasTexture;
  bumpMap: THREE.CanvasTexture;
  roughnessMap: THREE.CanvasTexture;
}

export interface RwfTextureBundle {
  notes: Record<RwfDenomination, RwfNoteTextureSet>;
  coin100: RwfCoinTextureSet;
  burlap: BurlapTextureSet;
  currencyBandMap: THREE.CanvasTexture;
  floorHalo: THREE.CanvasTexture;
  dispose: () => void;
}

interface NoteStackPalette {
  paperBase: string;
  tintLight: string;
  tintDark: string;
  edgeHex: number;
}

const NOTE_PALETTES: Record<RwfDenomination, NoteStackPalette> = {
  5000: {
    paperBase: "#f4dce2",
    tintLight: "#e39ab0",
    tintDark: "#a64564",
    edgeHex: 0xebd0d7,
  },
  2000: {
    paperBase: "#e5dff0",
    tintLight: "#afa0cf",
    tintDark: "#6a598f",
    edgeHex: 0xdcd5ea,
  },
  1000: {
    paperBase: "#d9eff2",
    tintLight: "#82c5d1",
    tintDark: "#387f94",
    edgeHex: 0xd0e9ed,
  },
  500: {
    paperBase: "#f0e7d6",
    tintLight: "#c9b38c",
    tintDark: "#826b47",
    edgeHex: 0xe6dcc8,
  },
};

function seededNoise(x: number, y: number, seed: number): number {
  const n = Math.sin(x * 127.1 + y * 311.7 + seed * 74.7) * 43758.5453123;
  return n - Math.floor(n);
}

/**
 * Generates an intaglio raised-ink + cotton-linen paper fiber bump map
 * directly from a loaded real Rwandan Franc scan.
 */
function populateBumpFromImage(
  targetCanvas: HTMLCanvasElement,
  targetTexture: THREE.CanvasTexture,
  img: HTMLImageElement,
  contrastBoost: number,
  isCoin: boolean,
): void {
  const w = targetCanvas.width;
  const h = targetCanvas.height;
  const ctx = targetCanvas.getContext("2d");
  if (!ctx) return;

  ctx.drawImage(img, 0, 0, w, h);
  const imgData = ctx.getImageData(0, 0, w, h);
  const data = imgData.data;

  // First pass: extract grayscale luminance
  const lum = new Float32Array(w * h);
  for (let i = 0; i < w * h; i += 1) {
    const idx = i * 4;
    lum[i] = (0.299 * data[idx] + 0.587 * data[idx + 1] + 0.114 * data[idx + 2]) / 255;
  }

  // Second pass: high-pass intaglio/emboss relief + fine material grain
  for (let y = 0; y < h; y += 1) {
    for (let x = 0; x < w; x += 1) {
      const i = y * w + x;
      const center = lum[i];
      const left = lum[y * w + Math.max(0, x - 1)];
      const right = lum[y * w + Math.min(w - 1, x + 1)];
      const up = lum[Math.max(0, y - 1) * w + x];
      const down = lum[Math.min(h - 1, y + 1) * w + x];
      const localAvg = (left + right + up + down) * 0.25;

      let heightVal: number;
      if (isCoin) {
        // Raised metallic coin relief: sharper edges + slight outer rim step
        const edgeRelief = (center - localAvg) * contrastBoost;
        const dx = (x / w - 0.5) * 2;
        const dy = (y / h - 0.5) * 2;
        const dist = Math.hypot(dx, dy);
        const rimLip = dist > 0.89 && dist < 0.985 ? 0.14 : 0;
        const ringStep = Math.abs(dist - 0.66) < 0.025 ? -0.1 : 0;
        heightVal = 0.5 + (center - 0.5) * 0.45 + edgeRelief + rimLip + ringStep;
      } else {
        // Banknote intaglio: darker printed ink sits slightly raised on cotton paper
        const inkRaise = (1.0 - center) * 0.26;
        const crispEdge = Math.abs(center - localAvg) * contrastBoost;
        const paperFiber = (seededNoise(x * 0.65, y * 0.65, 11) - 0.5) * 0.09;
        heightVal = 0.46 + inkRaise + crispEdge + paperFiber;
      }

      const byte = Math.max(0, Math.min(255, Math.round(heightVal * 255)));
      const idx = i * 4;
      data[idx] = byte;
      data[idx + 1] = byte;
      data[idx + 2] = byte;
      data[idx + 3] = 255;
    }
  }

  ctx.putImageData(imgData, 0, 0);
  targetTexture.needsUpdate = true;
}

function createInitialPaperBump(width: number, height: number): {
  canvas: HTMLCanvasElement;
  texture: THREE.CanvasTexture;
} {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");
  if (ctx) {
    ctx.fillStyle = "#808080";
    ctx.fillRect(0, 0, width, height);
  }
  const texture = new THREE.CanvasTexture(canvas);
  texture.needsUpdate = true;
  return { canvas, texture };
}

/**
 * Creates a realistic layered banknote brick side-edge texture showing
 * dozens of tightly stacked cotton-linen bills tinted by denomination.
 */
function createNoteStackSideTexture(denom: RwfDenomination): THREE.CanvasTexture {
  const width = 256;
  const height = 256;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");

  if (ctx) {
    const pal = NOTE_PALETTES[denom];
    ctx.fillStyle = pal.paperBase;
    ctx.fillRect(0, 0, width, height);

    const layers = 46;
    const rowH = height / layers;
    for (let i = 0; i < layers; i += 1) {
      const y = i * rowH;
      const n = seededNoise(i, denom, 7);
      // Alternating paper sheet brightness + crisp dark shadow hairline between bills
      ctx.fillStyle = n > 0.65 ? pal.tintLight : pal.paperBase;
      ctx.globalAlpha = 0.65 + n * 0.35;
      ctx.fillRect(0, y, width, rowH * 0.72);

      // Ink bleed segments along edge matching banknote border graphics
      ctx.fillStyle = pal.tintDark;
      ctx.globalAlpha = 0.24 + seededNoise(i * 3, denom, 19) * 0.28;
      ctx.fillRect(0, y, width * 0.14, rowH * 0.65);
      ctx.fillRect(width * 0.86, y, width * 0.14, rowH * 0.65);

      // Micro shadow crease between stacked sheets
      ctx.fillStyle = "#2b2024";
      ctx.globalAlpha = 0.22 + (i % 5 === 0 ? 0.14 : 0);
      ctx.fillRect(0, y + rowH * 0.76, width, Math.max(1, rowH * 0.24));
    }
    ctx.globalAlpha = 1;
  }

  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.wrapS = THREE.RepeatWrapping;
  texture.wrapT = THREE.RepeatWrapping;
  texture.anisotropy = 4;
  return texture;
}

/**
 * Generates crisp metallic reeded/milled coin rim textures (color + bump).
 */
function createCoinEdgeTextures(): {
  edgeMap: THREE.CanvasTexture;
  edgeBump: THREE.CanvasTexture;
} {
  const width = 256;
  const height = 64;
  const mapCanvas = document.createElement("canvas");
  mapCanvas.width = width;
  mapCanvas.height = height;
  const mCtx = mapCanvas.getContext("2d");

  const bumpCanvas = document.createElement("canvas");
  bumpCanvas.width = width;
  bumpCanvas.height = height;
  const bCtx = bumpCanvas.getContext("2d");

  const ridges = 32;
  const step = width / ridges;

  if (mCtx && bCtx) {
    for (let i = 0; i < ridges; i += 1) {
      const x = i * step;
      const g = mCtx.createLinearGradient(x, 0, x + step, 0);
      g.addColorStop(0, "#9b9ea3");
      g.addColorStop(0.35, "#eceef0");
      g.addColorStop(0.65, "#cfd2d6");
      g.addColorStop(1, "#7b7e84");
      mCtx.fillStyle = g;
      mCtx.fillRect(x, 0, step + 0.5, height);

      const bg = bCtx.createLinearGradient(x, 0, x + step, 0);
      bg.addColorStop(0, "#3a3a3a");
      bg.addColorStop(0.45, "#f5f5f5");
      bg.addColorStop(1, "#303030");
      bCtx.fillStyle = bg;
      bCtx.fillRect(x, 0, step + 0.5, height);
    }
  }

  const edgeMap = new THREE.CanvasTexture(mapCanvas);
  edgeMap.colorSpace = THREE.SRGBColorSpace;
  edgeMap.wrapS = THREE.RepeatWrapping;
  edgeMap.wrapT = THREE.ClampToEdgeWrapping;

  const edgeBump = new THREE.CanvasTexture(bumpCanvas);
  edgeBump.wrapS = THREE.RepeatWrapping;
  edgeBump.wrapT = THREE.ClampToEdgeWrapping;

  return { edgeMap, edgeBump };
}

/**
 * Synthesizes seamless tileable 512x512 woven burlap / jute sack PBR maps
 * (albedo, bump, roughness) inspired by the uploaded natural hessian money bag.
 */
function createBurlapTextures(anisotropy: number): BurlapTextureSet {
  const size = 512;
  const mapCanvas = document.createElement("canvas");
  mapCanvas.width = size;
  mapCanvas.height = size;
  const mCtx = mapCanvas.getContext("2d");

  const bumpCanvas = document.createElement("canvas");
  bumpCanvas.width = size;
  bumpCanvas.height = size;
  const bCtx = bumpCanvas.getContext("2d");

  const roughCanvas = document.createElement("canvas");
  roughCanvas.width = size;
  roughCanvas.height = size;
  const rCtx = roughCanvas.getContext("2d");

  if (mCtx && bCtx && rCtx) {
    const mapData = mCtx.createImageData(size, size);
    const bumpData = bCtx.createImageData(size, size);
    const roughData = rCtx.createImageData(size, size);

    const strands = 24; // 24x24 woven jute threads per tile
    const cell = size / strands;

    for (let y = 0; y < size; y += 1) {
      const rowIdx = Math.floor(y / cell);
      const ly = (y % cell) / cell; // 0..1 inside weft cell
      const weftRowVar = (seededNoise(rowIdx, 3, 1) - 0.5) * 18;

      for (let x = 0; x < size; x += 1) {
        const colIdx = Math.floor(x / cell);
        const lx = (x % cell) / cell; // 0..1 inside warp cell
        const warpColVar = (seededNoise(colIdx, 9, 2) - 0.5) * 18;

        // Distance from thread center across width (0 at center, 1 at gap)
        const dWarp = Math.abs(lx - 0.5) * 2;
        const dWeft = Math.abs(ly - 0.5) * 2;

        // Organic slight yarn thickness wobble
        const warpThickness = 0.78 + (seededNoise(colIdx, Math.floor(y / 6), 5) - 0.5) * 0.14;
        const weftThickness = 0.78 + (seededNoise(rowIdx, Math.floor(x / 6), 8) - 0.5) * 0.14;

        const warpProfile = Math.max(0, 1 - Math.pow(dWarp / warpThickness, 2.2));
        const weftProfile = Math.max(0, 1 - Math.pow(dWeft / weftThickness, 2.2));

        // Plain weave over-under alternation
        const warpOnTop = (rowIdx + colIdx) % 2 === 0;
        const warpArch = warpOnTop
          ? 0.55 + 0.45 * Math.sin(ly * Math.PI)
          : 0.28 + 0.3 * Math.sin(ly * Math.PI);
        const weftArch = !warpOnTop
          ? 0.55 + 0.45 * Math.sin(lx * Math.PI)
          : 0.28 + 0.3 * Math.sin(lx * Math.PI);

        const warpHeight = warpProfile * warpArch;
        const weftHeight = weftProfile * weftArch;
        const height = Math.max(warpHeight, weftHeight);

        // Fine twisted fiber striations along the dominant yarn
        const alongStrand = warpHeight >= weftHeight
          ? Math.sin((lx * 14 + ly * 3.5) * Math.PI) * 0.08
          : Math.sin((ly * 14 + lx * 3.5) * Math.PI) * 0.08;
        const microFray = (seededNoise(x * 0.8, y * 0.8, 31) - 0.5) * 0.1;

        const finalH = Math.max(0, Math.min(1, height + alongStrand + microFray));

        // Rich warm natural golden-jute color with dark recessed weave pores
        const threadVar = warpHeight >= weftHeight ? warpColVar : weftRowVar;
        const poreDarken = 0.26 + 0.74 * Math.pow(finalH, 0.78);
        const r = Math.max(0, Math.min(255, Math.round((214 + threadVar) * poreDarken)));
        const g = Math.max(0, Math.min(255, Math.round((168 + threadVar * 0.82) * poreDarken)));
        const b = Math.max(0, Math.min(255, Math.round((108 + threadVar * 0.55) * poreDarken)));

        const idx = (y * size + x) * 4;
        mapData.data[idx] = r;
        mapData.data[idx + 1] = g;
        mapData.data[idx + 2] = b;
        mapData.data[idx + 3] = 255;

        const bVal = Math.round(finalH * 255);
        bumpData.data[idx] = bVal;
        bumpData.data[idx + 1] = bVal;
        bumpData.data[idx + 2] = bVal;
        bumpData.data[idx + 3] = 255;

        // Matte fibrous burlap roughness (0.82 on raised fibers, 0.98 in gaps)
        const roughVal = Math.round((0.98 - finalH * 0.16) * 255);
        roughData.data[idx] = roughVal;
        roughData.data[idx + 1] = roughVal;
        roughData.data[idx + 2] = roughVal;
        roughData.data[idx + 3] = 255;
      }
    }

    mCtx.putImageData(mapData, 0, 0);
    bCtx.putImageData(bumpData, 0, 0);
    rCtx.putImageData(roughData, 0, 0);
  }

  const configureRepeat = (tex: THREE.CanvasTexture, isColor: boolean) => {
    if (isColor) tex.colorSpace = THREE.SRGBColorSpace;
    tex.wrapS = THREE.RepeatWrapping;
    tex.wrapT = THREE.RepeatWrapping;
    tex.repeat.set(5.5, 4.2);
    tex.anisotropy = anisotropy;
    tex.needsUpdate = true;
    return tex;
  };

  return {
    map: configureRepeat(new THREE.CanvasTexture(mapCanvas), true),
    bumpMap: configureRepeat(new THREE.CanvasTexture(bumpCanvas), false),
    roughnessMap: configureRepeat(new THREE.CanvasTexture(roughCanvas), false),
  };
}

function createCurrencyBandTexture(): THREE.CanvasTexture {
  const width = 128;
  const height = 256;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");
  if (ctx) {
    ctx.fillStyle = "#f4efe6";
    ctx.fillRect(0, 0, width, height);
    // Subtle paper fibers & crisp crimson border pinstripes
    ctx.fillStyle = "#e8e0d2";
    for (let i = 0; i < 600; i += 1) {
      const x = (i * 53) % width;
      const y = (i * 97) % height;
      ctx.fillRect(x, y, 2, 1);
    }
    ctx.fillStyle = "#ba181b";
    ctx.globalAlpha = 0.72;
    ctx.fillRect(8, 0, 4, height);
    ctx.fillRect(width - 12, 0, 4, height);
    ctx.globalAlpha = 1;
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 4;
  return tex;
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
    const grad = ctx.createRadialGradient(cx, cy, 24, cx, cy, 250);
    grad.addColorStop(0, "rgba(186, 24, 27, 0.34)");
    grad.addColorStop(0.54, "rgba(229, 56, 59, 0.12)");
    grad.addColorStop(1, "rgba(186, 24, 27, 0)");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, size, size);

    ctx.strokeStyle = "rgba(229, 56, 59, 0.45)";
    ctx.lineWidth = 2;
    for (const radius of [134, 180, 222]) {
      ctx.beginPath();
      ctx.arc(cx, cy, radius, 0, Math.PI * 2);
      ctx.stroke();
    }

    ctx.fillStyle = "rgba(229, 56, 59, 0.55)";
    const dots = 36;
    for (let i = 0; i < dots; i += 1) {
      const angle = (i / dots) * Math.PI * 2;
      ctx.beginPath();
      ctx.arc(cx + Math.cos(angle) * 201, cy + Math.sin(angle) * 201, 3, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

export function createRwfTextureBundle(maxAnisotropy = 8): RwfTextureBundle {
  const anisotropy = Math.max(1, Math.min(maxAnisotropy, 8));
  const loader = new THREE.TextureLoader();
  let disposed = false;

  const loadNoteFace = (
    url: string,
    bumpTarget: { canvas: HTMLCanvasElement; texture: THREE.CanvasTexture },
  ): THREE.Texture => {
    const tex = loader.load(url, (loaded) => {
      if (disposed) return;
      const img = loaded.image as HTMLImageElement | undefined;
      if (img) {
        populateBumpFromImage(bumpTarget.canvas, bumpTarget.texture, img, 1.85, false);
      }
    });
    tex.colorSpace = THREE.SRGBColorSpace;
    tex.anisotropy = anisotropy;
    tex.minFilter = THREE.LinearMipmapLinearFilter;
    tex.magFilter = THREE.LinearFilter;
    return tex;
  };

  const denoms: RwfDenomination[] = [5000, 2000, 1000, 500];
  const notes = {} as Record<RwfDenomination, RwfNoteTextureSet>;

  for (const denom of denoms) {
    const bumpFront = createInitialPaperBump(512, 256);
    const bumpBack = createInitialPaperBump(512, 256);
    notes[denom] = {
      front: loadNoteFace(`/textures/rwf/${denom}-front.jpg`, bumpFront),
      back: loadNoteFace(`/textures/rwf/${denom}-back.jpg`, bumpBack),
      bumpFront: bumpFront.texture,
      bumpBack: bumpBack.texture,
      stackSide: createNoteStackSideTexture(denom),
      edgeColor: NOTE_PALETTES[denom].edgeHex,
    };
  }

  const coinBumpFront = createInitialPaperBump(256, 256);
  const coinBumpBack = createInitialPaperBump(256, 256);

  const loadCoinFace = (
    url: string,
    bumpTarget: { canvas: HTMLCanvasElement; texture: THREE.CanvasTexture },
  ): THREE.Texture => {
    const tex = loader.load(url, (loaded) => {
      if (disposed) return;
      const img = loaded.image as HTMLImageElement | undefined;
      if (img) {
        populateBumpFromImage(bumpTarget.canvas, bumpTarget.texture, img, 2.4, true);
      }
    });
    tex.colorSpace = THREE.SRGBColorSpace;
    tex.anisotropy = anisotropy;
    tex.minFilter = THREE.LinearMipmapLinearFilter;
    tex.magFilter = THREE.LinearFilter;
    return tex;
  };

  const { edgeMap, edgeBump } = createCoinEdgeTextures();
  const coin100: RwfCoinTextureSet = {
    front: loadCoinFace("/textures/rwf/100-coin-front.jpg", coinBumpFront),
    back: loadCoinFace("/textures/rwf/100-coin-back.jpg", coinBumpBack),
    bumpFront: coinBumpFront.texture,
    bumpBack: coinBumpBack.texture,
    edgeMap,
    edgeBump,
  };

  const burlap = createBurlapTextures(anisotropy);
  const currencyBandMap = createCurrencyBandTexture();
  const floorHalo = createFloorHaloTexture();

  return {
    notes,
    coin100,
    burlap,
    currencyBandMap,
    floorHalo,
    dispose: () => {
      disposed = true;
      for (const denom of denoms) {
        notes[denom].front.dispose();
        notes[denom].back.dispose();
        notes[denom].bumpFront.dispose();
        notes[denom].bumpBack.dispose();
        notes[denom].stackSide.dispose();
      }
      coin100.front.dispose();
      coin100.back.dispose();
      coin100.bumpFront.dispose();
      coin100.bumpBack.dispose();
      coin100.edgeMap.dispose();
      coin100.edgeBump.dispose();
      burlap.map.dispose();
      burlap.bumpMap.dispose();
      burlap.roughnessMap.dispose();
      currencyBandMap.dispose();
      floorHalo.dispose();
    },
  };
}
