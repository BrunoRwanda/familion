import * as THREE from "three";
import type { RwfCoinDenomination, RwfDenomination, RwfTextureBundle } from "./rwfTextures";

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
}

interface CoinParticle {
  denom: RwfCoinDenomination;
  slotIndex: number;
  seed: number;
  podIndex: 0 | 1 | 2;
  angle: number;
  radius: number;
  height: number;
  spinSpeed: number;
}

function createCurvedBillGeometry(): THREE.PlaneGeometry {
  const geom = new THREE.PlaneGeometry(0.84, 0.42, 8, 2);
  const pos = geom.attributes.position;
  for (let i = 0; i < pos.count; i += 1) {
    const x = pos.getX(i);
    const y = pos.getY(i);
    // Natural crisp S-wave arch on each Rwandan Franc banknote
    const bendZ = Math.sin(x * 3.1) * 0.045 + Math.cos(y * 4.0) * 0.014;
    pos.setZ(i, bendZ);
  }
  geom.computeVertexNormals();
  return geom;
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

export function createMoneySystemRig(
  textures: RwfTextureBundle,
  isMobile: boolean,
): MoneySystemRig {
  const group = new THREE.Group();
  const geometries: THREE.BufferGeometry[] = [];
  const materials: THREE.Material[] = [];

  const billGeom = createCurvedBillGeometry();
  const coinGeom = new THREE.CylinderGeometry(0.16, 0.16, 0.032, 24);
  geometries.push(billGeom, coinGeom);

  const noteDenoms: RwfDenomination[] = [5000, 2000, 1000, 500];
  const countsPerNote: Record<RwfDenomination, number> = isMobile
    ? { 5000: 18, 2000: 14, 1000: 12, 500: 10 }
    : { 5000: 36, 2000: 28, 1000: 24, 500: 20 };

  const noteMeshes = {} as Record<RwfDenomination, THREE.InstancedMesh>;
  const bills: BillParticle[] = [];

  let globalSeed = 1;
  for (const denom of noteDenoms) {
    const mat = new THREE.MeshStandardMaterial({
      map: textures.notes[denom],
      roughness: 0.34,
      metalness: 0.08,
      side: THREE.DoubleSide,
    });
    materials.push(mat);

    const count = countsPerNote[denom];
    const inst = new THREE.InstancedMesh(billGeom, mat, count);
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
        orbitAngle: frac * Math.PI * 2 + (globalSeed % 7) * 0.25,
        orbitRadius: 0.35 + ((globalSeed * 17) % 10) * 0.085,
        heightOffset: 0.95 + ((globalSeed * 23) % 10) * 0.11,
        spinSpeed: 0.45 + (i % 5) * 0.16,
      });
    }
  }

  // RWF Coins (100 FRW & 50 FRW)
  const coinDenoms: RwfCoinDenomination[] = [100, 50];
  const countsPerCoin: Record<RwfCoinDenomination, number> = isMobile
    ? { 100: 16, 50: 12 }
    : { 100: 32, 50: 24 };

  const coinMeshes = {} as Record<RwfCoinDenomination, THREE.InstancedMesh>;
  const coins: CoinParticle[] = [];

  for (const denom of coinDenoms) {
    const faceMat = new THREE.MeshStandardMaterial({
      map: textures.coins[denom].map,
      bumpMap: textures.coins[denom].bumpMap,
      bumpScale: 0.018,
      roughness: 0.22,
      metalness: 0.82,
    });
    const edgeMat = new THREE.MeshStandardMaterial({
      color: denom === 100 ? 0xd3d3d3 : 0xe76f51,
      roughness: 0.24,
      metalness: 0.88,
    });
    materials.push(faceMat, edgeMat);

    const count = countsPerCoin[denom];
    const inst = new THREE.InstancedMesh(coinGeom, [edgeMat, faceMat, faceMat], count);
    inst.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
    group.add(inst);
    coinMeshes[denom] = inst;

    for (let i = 0; i < count; i += 1) {
      globalSeed += 1;
      coins.push({
        denom,
        slotIndex: i,
        seed: globalSeed * 1.91,
        podIndex: (i % 3) as 0 | 1 | 2,
        angle: (i / count) * Math.PI * 2,
        radius: 0.52 + (i % 6) * 0.16,
        height: 1.0 + (i % 5) * 0.22,
        spinSpeed: 1.1 + (i % 4) * 0.35,
      });
    }
  }

  // Reusable scratch objects (zero per-frame heap allocations!)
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
      mouthOrigin.set(bagPos.x, bagPos.y + 1.18 * bagScale, bagPos.z);
      const spreadScale = mobileFlag ? 0.78 : 1.0;

      // Update every RWF banknote instance
      for (const bill of bills) {
        const a = bill.orbitAngle + time * bill.spinSpeed * 0.45;
        const bob = Math.sin(time * 1.8 + bill.seed) * 0.14;

        // 1. Home position: lush fountain nestled inside & overflowing above the bag mouth
        homePos.set(
          bagPos.x + Math.cos(a) * bill.orbitRadius * bagScale,
          bagPos.y + (bill.heightOffset + bob * 0.6) * bagScale,
          bagPos.z + Math.sin(a) * bill.orbitRadius * bagScale,
        );

        // 2. Outflow target: flows to one of the 3 Custody Orbs (or Handover/Expense/Personal)
        const basePod = custodyTargets[bill.podIndex];
        const nextPod = custodyTargets[(bill.podIndex + 1) % 3];

        if (scopeSplit > 0.05 && bill.isPersonal) {
          // Private bills orbit safely inside the frosted Personal Glass Dome
          const pa = a * 1.3;
          targetPos.set(
            personalTarget.x + Math.cos(pa) * 0.52,
            personalTarget.y + Math.sin(pa * 1.5) * 0.38,
            personalTarget.z + Math.sin(pa) * 0.52,
          );
        } else if (handoverPhase > 0.05 && bill.isExpense) {
          // Everyday 500/1000 FRW bills fan outward in a playful circular expense orbit
          const expRadius = (2.85 + (bill.slotIndex % 4) * 0.35) * spreadScale;
          targetPos.set(
            bagPos.x + Math.cos(a * 0.85) * expRadius,
            bagPos.y + Math.sin(bill.seed + time * 0.9) * 1.35,
            bagPos.z + Math.sin(a * 0.85) * expRadius * 0.72,
          );
        } else {
          // Custody Orb & smooth Handover arc to next custodian pod
          const hop = handoverPhase * ((Math.sin(time * 1.15 + bill.seed) + 1) * 0.5);
          targetPos.lerpVectors(basePod, nextPod, hop);
          targetPos.x += Math.cos(a * 1.6) * 0.44;
          targetPos.y += Math.sin(a * 1.3) * 0.34 + Math.sin(hop * Math.PI) * 0.55;
          targetPos.z += Math.sin(a * 1.6) * 0.44;
        }

        // Smooth curved Bezier lift from bag mouth out to target
        ctrl1.set(
          mouthOrigin.x + Math.cos(bill.orbitAngle) * 0.75,
          mouthOrigin.y + 1.35,
          mouthOrigin.z + Math.sin(bill.orbitAngle) * 0.75,
        );
        ctrl2.set(
          (mouthOrigin.x + targetPos.x) * 0.5,
          Math.max(mouthOrigin.y, targetPos.y) + 0.9,
          (mouthOrigin.z + targetPos.z) * 0.5 + 0.5,
        );

        const tOut = THREE.MathUtils.clamp(billOutflow, 0, 1);
        cubicBezierPoint(homePos, ctrl1, ctrl2, targetPos, tOut, flowPos);

        // 3. Act 5 Return Vortex: RWF bills spiral back INTO the giant bag & grow BIG!
        const vortexAngle = a + returnVortex * 3.8;
        const tightR = THREE.MathUtils.lerp(1.45, 0.46, returnVortex) * bagScale;
        vortexPos.set(
          bagPos.x + Math.cos(vortexAngle) * tightR,
          bagPos.y + (1.28 + (bill.slotIndex % 6) * 0.13 + bob * 0.4) * bagScale,
          bagPos.z + Math.sin(vortexAngle) * tightR,
        );

        finalPos.lerpVectors(flowPos, vortexPos, returnVortex);
        dummy.position.copy(finalPos);

        // Graceful banknote flutter rotation
        dummy.rotation.set(
          Math.sin(time * 1.4 + bill.seed) * 0.55 + tOut * 0.4,
          vortexAngle + Math.PI * 0.5,
          Math.cos(time * 1.1 + bill.seed) * 0.42,
        );

        // Notes visibly scale BIGGER as they return to pack the giant bag
        const denomBoost = bill.denom === 5000 ? 1.14 : 1.0;
        const scale =
          denomBoost * (0.76 + (1 - tOut) * 0.16 + returnVortex * 0.48) * (0.85 + bagScale * 0.15);
        dummy.scale.setScalar(scale);
        dummy.updateMatrix();
        noteMeshes[bill.denom].setMatrixAt(bill.slotIndex, dummy.matrix);
      }

      for (const denom of noteDenoms) {
        noteMeshes[denom].instanceMatrix.needsUpdate = true;
      }

      // Update every RWF Coin instance
      for (const coin of coins) {
        const a = coin.angle + time * coin.spinSpeed * 0.55;
        const pod = custodyTargets[coin.podIndex];

        homePos.set(
          bagPos.x + Math.cos(a) * coin.radius * bagScale,
          bagPos.y + (coin.height + Math.sin(time * 2.2 + coin.seed) * 0.18) * bagScale,
          bagPos.z + Math.sin(a) * coin.radius * bagScale,
        );

        targetPos.set(
          pod.x + Math.cos(a * 1.8) * 0.62,
          pod.y + Math.sin(a * 1.4) * 0.52,
          pod.z + Math.sin(a * 1.8) * 0.62,
        );

        flowPos.lerpVectors(homePos, targetPos, billOutflow * 0.85);

        vortexPos.set(
          bagPos.x + Math.cos(a * 1.5) * (0.72 + (coin.slotIndex % 4) * 0.18) * bagScale,
          bagPos.y + (1.42 + (coin.slotIndex % 5) * 0.14) * bagScale,
          bagPos.z + Math.sin(a * 1.5) * (0.72 + (coin.slotIndex % 4) * 0.18) * bagScale,
        );

        finalPos.lerpVectors(flowPos, vortexPos, returnVortex);
        dummy.position.copy(finalPos);
        dummy.rotation.set(
          Math.PI * 0.5 + Math.sin(time * 2.0 + coin.seed) * 0.35,
          time * coin.spinSpeed + coin.seed,
          Math.cos(time * 1.5 + coin.seed) * 0.25,
        );
        dummy.scale.setScalar(0.88 + returnVortex * 0.42);
        dummy.updateMatrix();
        coinMeshes[coin.denom].setMatrixAt(coin.slotIndex, dummy.matrix);
      }

      for (const denom of coinDenoms) {
        coinMeshes[denom].instanceMatrix.needsUpdate = true;
      }
    },
    dispose: () => {
      geometries.forEach((g) => g.dispose());
      materials.forEach((m) => m.dispose());
    },
  };
}
