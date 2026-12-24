import * as THREE from "three";
import type { RwfDenomination, RwfTextureBundle } from "./rwfTextures";

export interface RwfMoneyMaterialPalette {
  /** [frontMat, backMat, edgeMat] matching createReal3DBillGeometry groups 0, 1, 2 */
  notes: Record<
    RwfDenomination,
    [THREE.MeshStandardMaterial, THREE.MeshStandardMaterial, THREE.MeshStandardMaterial]
  >;
  /** 6-face BoxGeometry materials: [+X side, -X side, +Y front, -Y back, +Z side, -Z side] */
  bundles: Record<RwfDenomination, THREE.MeshStandardMaterial[]>;
  /** Crisp paper currency strap band material */
  strap: THREE.MeshStandardMaterial;
  /** [reededRimMat, obverseMat, reverseMat] matching createReal3DCoinGeometry groups 0, 1, 2 */
  coin100: [THREE.MeshStandardMaterial, THREE.MeshStandardMaterial, THREE.MeshStandardMaterial];
  dispose: () => void;
}

const DENOMS: RwfDenomination[] = [5000, 2000, 1000, 500];

/**
 * Builds shared PBR materials for true 3D front-and-back Rwandan Franc banknotes,
 * stacked currency bundles, and the bimetallic 100 RWF coin.
 */
export function createRwfMoneyMaterials(
  textures: RwfTextureBundle,
): RwfMoneyMaterialPalette {
  const disposable: THREE.Material[] = [];

  const notes = {} as RwfMoneyMaterialPalette["notes"];
  const bundles = {} as RwfMoneyMaterialPalette["bundles"];

  for (const denom of DENOMS) {
    const tex = textures.notes[denom];

    const frontMat = new THREE.MeshStandardMaterial({
      map: tex.front,
      bumpMap: tex.bumpFront,
      bumpScale: 0.008,
      roughness: 0.56,
      metalness: 0.05,
    });
    const backMat = new THREE.MeshStandardMaterial({
      map: tex.back,
      bumpMap: tex.bumpBack,
      bumpScale: 0.008,
      roughness: 0.56,
      metalness: 0.05,
    });
    const edgeMat = new THREE.MeshStandardMaterial({
      color: tex.edgeColor,
      roughness: 0.78,
      metalness: 0.02,
    });
    const stackSideMat = new THREE.MeshStandardMaterial({
      map: tex.stackSide,
      bumpMap: tex.stackSide,
      bumpScale: 0.012,
      roughness: 0.76,
      metalness: 0.02,
    });

    disposable.push(frontMat, backMat, edgeMat, stackSideMat);
    notes[denom] = [frontMat, backMat, edgeMat];
    bundles[denom] = [
      stackSideMat,
      stackSideMat,
      frontMat,
      backMat,
      stackSideMat,
      stackSideMat,
    ];
  }

  const strap = new THREE.MeshStandardMaterial({
    map: textures.currencyBandMap,
    roughness: 0.68,
    metalness: 0.03,
  });
  disposable.push(strap);

  const coinRimMat = new THREE.MeshStandardMaterial({
    map: textures.coin100.edgeMap,
    bumpMap: textures.coin100.edgeBump,
    bumpScale: 0.018,
    roughness: 0.24,
    metalness: 0.88,
  });
  const coinFrontMat = new THREE.MeshStandardMaterial({
    map: textures.coin100.front,
    bumpMap: textures.coin100.bumpFront,
    bumpScale: 0.022,
    roughness: 0.26,
    metalness: 0.78,
  });
  const coinBackMat = new THREE.MeshStandardMaterial({
    map: textures.coin100.back,
    bumpMap: textures.coin100.bumpBack,
    bumpScale: 0.022,
    roughness: 0.26,
    metalness: 0.78,
  });
  disposable.push(coinRimMat, coinFrontMat, coinBackMat);

  return {
    notes,
    bundles,
    strap,
    coin100: [coinRimMat, coinFrontMat, coinBackMat],
    dispose: () => {
      disposable.forEach((m) => m.dispose());
    },
  };
}
