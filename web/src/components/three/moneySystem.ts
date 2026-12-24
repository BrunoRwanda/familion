import * as THREE from "three";
import {
  createReal3DBillGeometry,
  createReal3DCoinGeometry,
  getRwfBillDimensions,
} from "./moneyGeometry";
import type { RwfMoneyMaterialPalette } from "./moneyMaterials";
import type { RwfDenomination } from "./rwfTextures";

export interface MoneySystemRig {
  group: THREE.Group;
  update: (params: {
    time: number;
    bagPos: THREE.Vector3;
    bagScale: number;
    billOutflow: number;
    handoverPhase: number;
    scopeSplit: number;
    returnVortex: number;
    custodyTargets: [THREE.Vector3, THREE.Vector3, THREE.Vector3];
    personalTarget: THREE.Vector3;
    isMobile: boolean;
  }) => void;
  dispose: () => void;
}

interface BillParticle {
  denom: RwfDenomination;
  slotIndex: number;
  seed: number;
  podIndex: 0 | 1 | 2;
  isPersonal: boolean;
  isExpense: boolean;
  orbitAngle: number;
  orbitRadius: number;
  heightOffset: number;
  spinSpeed: number;
  showBackPhase: number;
}

interface CoinParticle {
  slotIndex: number;
  seed: number;
  podIndex: 0 | 1 | 2;
  angle: number;
  radius: number;
  height: number;
  spinSpeed: number;
}

function cubicBezierPoint(
  p0: THREE.Vector3,
  p1: THREE.Vector3,
  p2: THREE.Vector3,
  p3: THREE.Vector3,
  t: number,
  out: THREE.Vector3,
): THREE.Vector3 {
  const u = 1 - t;
  const tt = t * t;
  const uu = u * u;
  const uuu = uu * u;
  const ttt = tt * t;

  out.set(
    uuu * p0.x + 3 * uu * t * p1.x + 3 * u * tt * p2.x + ttt * p3.x,
    uuu * p0.y + 3 * uu * t * p1.y + 3 * u * tt * p2.y + ttt * p3.y,
    uuu * p0.z + 3 * uu * t * p1.z + 3 * u * tt * p2.z + ttt * p3.z,
  );
  return out;
}

/**
 * Instanced true 3D front-and-back Rwandan Franc banknote & 100 RWF bimetallic
 * coin particle choreography orbiting & flowing out of the woven burlap sack.
 */
export function createMoneySystemRig(
  moneyMats: RwfMoneyMaterialPalette,
  isMobile: boolean,
): MoneySystemRig {
  const group = new THREE.Group();
  const geometries: THREE.BufferGeometry[] = [];

  const noteDenoms: RwfDenomination[] = [5000, 2000, 1000, 500];
  const countsPerNote: Record<RwfDenomination, number> = isMobile
    ? { 5000: 14, 2000: 12, 1000: 10, 500: 8 }
    : { 5000: 28, 2000: 24, 1000: 20, 500: 18 };

  const noteMeshes = {} as Record<RwfDenomination, THREE.InstancedMesh>;
  const bills: BillParticle[] = [];

  let globalSeed = 1;
  for (const denom of noteDenoms) {
    const dims = getRwfBillDimensions(denom);
    const billGeom = createReal3DBillGeometry({
      width: dims.width * 0.88,
      height: dims.height * 0.88,
      thickness: 0.0055,
      segmentsX: 10,
      segmentsY: 3,
      curveStrength: 0.036,
    });
    geometries.push(billGeom);

    const count = countsPerNote[denom];
    // Multi-material InstancedMesh: [frontMat, backMat, edgeMat]
    const inst = new THREE.InstancedMesh(billGeom, moneyMats.notes[denom], count);
    inst.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
    group.add(inst);
    noteMeshes[denom] = inst;

    for (let i = 0; i < count; i += 1) {
      globalSeed += 1;
      const frac = i / count;
      bills.push({
        denom,
        slotIndex: i,
        seed: globalSeed * 1.371,
        podIndex: (i % 3) as 0 | 1 | 2,
        isPersonal: i % 4 === 0,
        isExpense: denom === 500 || (denom === 1000 && i % 2 === 0),
        orbitAngle: frac * Math.PI * 2 + (globalSeed % 7) * 0.28,
        orbitRadius: 0.62 + ((globalSeed * 17) % 10) * 0.11,
        heightOffset: 1.18 + ((globalSeed * 23) % 10) * 0.12,
        spinSpeed: 0.42 + (i % 5) * 0.14,
        showBackPhase: (i % 2) * Math.PI,
      });
    }
  }

  // Real 100 RWF Bimetallic Coins (Obverse Coat of Arms + Reverse 100 FRW / 2007 + Reeded Rim)
  const coinGeom = createReal3DCoinGeometry({
    radius: 0.185,
    thickness: 0.032,
    radialSegments: 36,
  });
  geometries.push(coinGeom);

  const coinCount = isMobile ? 18 : 34;
  const coinMesh = new THREE.InstancedMesh(coinGeom, moneyMats.coin100, coinCount);
  coinMesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
  group.add(coinMesh);

  const coins: CoinParticle[] = [];
  for (let i = 0; i < coinCount; i += 1) {
    globalSeed += 1;
    coins.push({
      slotIndex: i,
      seed: globalSeed * 1.91,
      podIndex: (i % 3) as 0 | 1 | 2,
      angle: (i / coinCount) * Math.PI * 2,
      radius: 0.76 + (i % 6) * 0.17,
      height: 1.05 + (i % 5) * 0.24,
      spinSpeed: 1.05 + (i % 4) * 0.32,
    });
  }

  // Reusable scratch objects (zero per-frame heap allocations)
  const dummy = new THREE.Object3D();
  const mouthOrigin = new THREE.Vector3();
  const ctrl1 = new THREE.Vector3();
  const ctrl2 = new THREE.Vector3();
  const homePos = new THREE.Vector3();
  const targetPos = new THREE.Vector3();
  const flowPos = new THREE.Vector3();
  const vortexPos = new THREE.Vector3();
  const finalPos = new THREE.Vector3();

  return {
    group,
    update: ({
      time,
      bagPos,
      bagScale,
      billOutflow,
      handoverPhase,
      scopeSplit,
      returnVortex,
      custodyTargets,
      personalTarget,
      isMobile: mobileFlag,
    }) => {
      mouthOrigin.set(bagPos.x, bagPos.y + 1.02 * bagScale, bagPos.z);
      const spreadScale = mobileFlag ? 0.78 : 1.0;

      // Update every true double-sided RWF banknote instance
      for (const bill of bills) {
        const a = bill.orbitAngle + time * bill.spinSpeed * 0.42;
        const bob = Math.sin(time * 1.7 + bill.seed) * 0.14;

        // 1. Home position: lush buoyant halo rising above the burlap bag's overflowing crown
        homePos.set(
          bagPos.x + Math.cos(a) * bill.orbitRadius * bagScale,
          bagPos.y + (bill.heightOffset + bob * 0.65) * bagScale,
          bagPos.z + Math.sin(a) * bill.orbitRadius * bagScale,
        );

        // 2. Outflow target: flows to 3 Custody Orbs (or Handover/Expense/Personal)
        const basePod = custodyTargets[bill.podIndex];
        const nextPod = custodyTargets[(bill.podIndex + 1) % 3];

        if (scopeSplit > 0.05 && bill.isPersonal) {
          const pa = a * 1.25;
          targetPos.set(
            personalTarget.x + Math.cos(pa) * 0.54,
            personalTarget.y + Math.sin(pa * 1.45) * 0.38,
            personalTarget.z + Math.sin(pa) * 0.54,
          );
        } else if (handoverPhase > 0.05 && bill.isExpense) {
          const expRadius = (2.85 + (bill.slotIndex % 4) * 0.36) * spreadScale;
          targetPos.set(
            bagPos.x + Math.cos(a * 0.85) * expRadius,
            bagPos.y + Math.sin(bill.seed + time * 0.9) * 1.35,
            bagPos.z + Math.sin(a * 0.85) * expRadius * 0.72,
          );
        } else {
          const hop = handoverPhase * ((Math.sin(time * 1.15 + bill.seed) + 1) * 0.5);
          targetPos.lerpVectors(basePod, nextPod, hop);
          targetPos.x += Math.cos(a * 1.55) * 0.46;
          targetPos.y += Math.sin(a * 1.3) * 0.34 + Math.sin(hop * Math.PI) * 0.55;
          targetPos.z += Math.sin(a * 1.55) * 0.46;
        }

        ctrl1.set(
          mouthOrigin.x + Math.cos(bill.orbitAngle) * 0.8,
          mouthOrigin.y + 1.35,
          mouthOrigin.z + Math.sin(bill.orbitAngle) * 0.8,
        );
        ctrl2.set(
          (mouthOrigin.x + targetPos.x) * 0.5,
          Math.max(mouthOrigin.y, targetPos.y) + 0.9,
          (mouthOrigin.z + targetPos.z) * 0.5 + 0.5,
        );

        const tOut = THREE.MathUtils.clamp(billOutflow, 0, 1);
        cubicBezierPoint(homePos, ctrl1, ctrl2, targetPos, tOut, flowPos);

        // 3. Act 5 Return Vortex: notes spiral back INTO the burlap sack & grow BIG
        const vortexAngle = a + returnVortex * 3.8;
        const tightR = THREE.MathUtils.lerp(1.5, 0.54, returnVortex) * bagScale;
        vortexPos.set(
          bagPos.x + Math.cos(vortexAngle) * tightR,
          bagPos.y + (1.28 + (bill.slotIndex % 6) * 0.14 + bob * 0.4) * bagScale,
          bagPos.z + Math.sin(vortexAngle) * tightR,
        );

        finalPos.lerpVectors(flowPos, vortexPos, returnVortex);
        dummy.position.copy(finalPos);

        // Graceful banknote flutter turning smoothly so both Front & Back faces gleam
        dummy.rotation.set(
          Math.sin(time * 1.25 + bill.seed) * 0.48 + tOut * 0.32,
          vortexAngle + bill.showBackPhase + time * 0.35,
          Math.cos(time * 1.05 + bill.seed) * 0.36,
        );

        const denomBoost = bill.denom === 5000 ? 1.12 : 1.0;
        const scale =
          denomBoost *
          (0.74 + (1 - tOut) * 0.14 + returnVortex * 0.42) *
          (0.85 + bagScale * 0.15);
        dummy.scale.setScalar(scale);
        dummy.updateMatrix();
        noteMeshes[bill.denom].setMatrixAt(bill.slotIndex, dummy.matrix);
      }

      for (const denom of noteDenoms) {
        noteMeshes[denom].instanceMatrix.needsUpdate = true;
      }

      // Update every real 100 RWF bimetallic coin instance
      for (const coin of coins) {
        const a = coin.angle + time * coin.spinSpeed * 0.52;
        const pod = custodyTargets[coin.podIndex];

        homePos.set(
          bagPos.x + Math.cos(a) * coin.radius * bagScale,
          bagPos.y + (coin.height + Math.sin(time * 2.0 + coin.seed) * 0.18) * bagScale,
          bagPos.z + Math.sin(a) * coin.radius * bagScale,
        );

        targetPos.set(
          pod.x + Math.cos(a * 1.7) * 0.64,
          pod.y + Math.sin(a * 1.35) * 0.52,
          pod.z + Math.sin(a * 1.7) * 0.64,
        );

        flowPos.lerpVectors(homePos, targetPos, billOutflow * 0.85);

        vortexPos.set(
          bagPos.x + Math.cos(a * 1.45) * (0.82 + (coin.slotIndex % 4) * 0.18) * bagScale,
          bagPos.y + (1.42 + (coin.slotIndex % 5) * 0.15) * bagScale,
          bagPos.z + Math.sin(a * 1.45) * (0.82 + (coin.slotIndex % 4) * 0.18) * bagScale,
        );

        finalPos.lerpVectors(flowPos, vortexPos, returnVortex);
        dummy.position.copy(finalPos);
        // Upright tumbling spin showing both Obverse (Coat of Arms) and Reverse (100 FRW)
        dummy.rotation.set(
          Math.sin(time * 1.7 + coin.seed) * 0.32,
          time * coin.spinSpeed + coin.seed,
          Math.cos(time * 1.3 + coin.seed) * 0.24,
        );
        dummy.scale.setScalar(0.86 + returnVortex * 0.38);
        dummy.updateMatrix();
        coinMesh.setMatrixAt(coin.slotIndex, dummy.matrix);
      }
      coinMesh.instanceMatrix.needsUpdate = true;
    },
    dispose: () => {
      geometries.forEach((g) => g.dispose());
    },
  };
}
