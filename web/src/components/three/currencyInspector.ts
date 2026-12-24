import * as THREE from "three";
import {
  createReal3DBillGeometry,
  createReal3DCoinGeometry,
  getRwfBillDimensions,
} from "./moneyGeometry";
import type { RwfMoneyMaterialPalette } from "./moneyMaterials";
import type { RwfDenomination, RwfInspectableCurrency } from "./rwfTextures";

export type ShowcaseSelection = "bag" | RwfInspectableCurrency;

export interface CurrencyInspectorRig {
  group: THREE.Group;
  update: (params: {
    time: number;
    selection: ShowcaseSelection;
    dragYaw: number;
    dragPitch: number;
    flipAngle: number;
    isMobile: boolean;
  }) => void;
  dispose: () => void;
}

/**
 * Hero close-up 3D Currency Inspector rig displaying each real Rwandan Franc
 * banknote (5000, 2000, 1000, 500 RWF) and the bimetallic 100 RWF coin in
 * high-resolution 3D with full front, back, paper thickness, and reeded edge details.
 */
export function createCurrencyInspectorRig(
  moneyMats: RwfMoneyMaterialPalette,
): CurrencyInspectorRig {
  const group = new THREE.Group();
  group.visible = false;
  const geometries: THREE.BufferGeometry[] = [];

  const items = {} as Record<RwfInspectableCurrency, THREE.Mesh>;
  const noteDenoms: RwfDenomination[] = [5000, 2000, 1000, 500];

  for (const denom of noteDenoms) {
    const dims = getRwfBillDimensions(denom);
    const geom = createReal3DBillGeometry({
      width: dims.width * 2.75,
      height: dims.height * 2.75,
      thickness: 0.016,
      segmentsX: 24,
      segmentsY: 6,
      curveStrength: 0.068,
    });
    geometries.push(geom);

    const mesh = new THREE.Mesh(geom, moneyMats.notes[denom]);
    mesh.visible = false;
    group.add(mesh);
    items[denom] = mesh;
  }

  // Hero 100 RWF bimetallic coin with high-density reeded edge & embossed faces
  const coinGeom = createReal3DCoinGeometry({
    radius: 1.08,
    thickness: 0.155,
    radialSegments: 96,
  });
  geometries.push(coinGeom);

  const coinMesh = new THREE.Mesh(coinGeom, moneyMats.coin100);
  coinMesh.visible = false;
  group.add(coinMesh);
  items[100] = coinMesh;

  let reveal = 0;
  let activeKey: RwfInspectableCurrency = 5000;

  return {
    group,
    update: ({ time, selection, dragYaw, dragPitch, flipAngle, isMobile }) => {
      const inspecting = selection !== "bag";
      if (inspecting) {
        activeKey = selection;
      }

      const targetReveal = inspecting ? 1 : 0;
      reveal += (targetReveal - reveal) * 0.14;

      if (reveal < 0.01) {
        group.visible = false;
        return;
      }

      group.visible = true;
      for (const key of [5000, 2000, 1000, 500, 100] as const) {
        items[key].visible = key === activeKey;
      }

      const activeMesh = items[activeKey];
      const baseScale = isMobile ? 0.72 : 1.0;
      group.scale.setScalar(Math.max(0.001, reveal * baseScale));
      group.position.set(isMobile ? 0 : 0.78, Math.sin(time * 1.45) * 0.075, 1.35);

      // Gentle turntable showcase + user drag & front/back flip angle
      const autoSpin = time * 0.42;
      activeMesh.rotation.y = autoSpin + dragYaw + flipAngle;
      activeMesh.rotation.x = Math.sin(time * 0.85) * 0.11 + dragPitch;
      activeMesh.rotation.z = Math.cos(time * 0.72) * 0.045;
    },
    dispose: () => {
      geometries.forEach((g) => g.dispose());
    },
  };
}
