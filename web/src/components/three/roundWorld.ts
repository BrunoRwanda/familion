import * as THREE from "three";
import { BRAND_HEX, type SceneThemeTokens } from "./palette";
import type { RwfTextureBundle } from "./rwfTextures";

export interface CustodyOrbPose {
  position: THREE.Vector3;
  scale: number;
}

export interface RoundWorldRig {
  group: THREE.Group;
  custodyTargets: [THREE.Vector3, THREE.Vector3, THREE.Vector3];
  personalTarget: THREE.Vector3;
  update: (params: {
    time: number;
    bagPos: THREE.Vector3;
    custodyOpacity: number;
    shieldOpacity: number;
    returnVortex: number;
    isMobile: boolean;
  }) => void;
  applyTheme: (tokens: SceneThemeTokens) => void;
  dispose: () => void;
}

interface OrbitSphereSpec {
  mesh: THREE.Mesh;
  radius: number;
  height: number;
  speed: number;
  phase: number;
  bobAmp: number;
}

export function createRoundWorldRig(
  textures: RwfTextureBundle,
  initialTokens: SceneThemeTokens,
): RoundWorldRig {
  const group = new THREE.Group();
  const geometries: THREE.BufferGeometry[] = [];
  const materials: THREE.Material[] = [];

  // 1. Orbiting glossy crimson, deep-red, and pearl spheres ("round things around")
  const sphereGeom = new THREE.SphereGeometry(1, 28, 28);
  geometries.push(sphereGeom);

  const crimsonSphereMat = new THREE.MeshPhysicalMaterial({
    color: BRAND_HEX.primary,
    emissive: BRAND_HEX.primaryDeep,
    emissiveIntensity: 0.25,
    roughness: 0.16,
    metalness: 0.08,
    clearcoat: 1.0,
    clearcoatRoughness: 0.12,
  });
  const brightSphereMat = new THREE.MeshPhysicalMaterial({
    color: BRAND_HEX.primaryHover,
    emissive: BRAND_HEX.primary,
    emissiveIntensity: 0.24,
    roughness: 0.18,
    metalness: 0.05,
    clearcoat: 0.9,
  });
  const pearlSphereMat = new THREE.MeshPhysicalMaterial({
    color: initialTokens.pearlColor,
    roughness: 0.22,
    metalness: 0.12,
    clearcoat: 0.85,
  });
  materials.push(crimsonSphereMat, brightSphereMat, pearlSphereMat);

  const orbitSpecs: OrbitSphereSpec[] = [];
  const orbitCount = 18;
  for (let i = 0; i < orbitCount; i += 1) {
    const mat =
      i % 3 === 0 ? crimsonSphereMat : i % 3 === 1 ? brightSphereMat : pearlSphereMat;
    const mesh = new THREE.Mesh(sphereGeom, mat);
    const size = 0.09 + ((i * 37) % 10) * 0.028;
    mesh.scale.setScalar(size);
    group.add(mesh);

    orbitSpecs.push({
      mesh,
      radius: 2.35 + (i % 5) * 0.62,
      height: -1.35 + ((i * 53) % 10) * 0.34,
      speed: 0.16 + (i % 4) * 0.06,
      phase: (i / orbitCount) * Math.PI * 2,
      bobAmp: 0.12 + (i % 3) * 0.07,
    });
  }

  // 2. Concentric satin torus rings framing the bag
  const ringMat = new THREE.MeshStandardMaterial({
    color: initialTokens.ringColor,
    emissive: BRAND_HEX.primaryDeep,
    emissiveIntensity: 0.2,
    roughness: 0.24,
    metalness: 0.35,
    transparent: true,
    opacity: initialTokens.ringOpacity,
  });
  materials.push(ringMat);

  const ringRadii = [2.15, 2.95, 3.8];
  const rings: THREE.Mesh[] = [];
  for (let i = 0; i < ringRadii.length; i += 1) {
    const tGeom = new THREE.TorusGeometry(ringRadii[i], 0.022 + i * 0.005, 16, 96);
    const tMesh = new THREE.Mesh(tGeom, ringMat);
    tMesh.rotation.x = Math.PI * (0.42 + i * 0.11);
    tMesh.rotation.y = i * 0.55;
    group.add(tMesh);
    geometries.push(tGeom);
    rings.push(tMesh);
  }

  // 3. Three rounded glass Custody Wallet Orbs (Cash, MoMo, Bank)
  const orbGeom = new THREE.SphereGeometry(0.54, 32, 32);
  const orbRingGeom = new THREE.TorusGeometry(0.68, 0.026, 14, 64);
  const orbCoreGeom = new THREE.SphereGeometry(0.18, 20, 20);
  geometries.push(orbGeom, orbRingGeom, orbCoreGeom);

  const orbGlassMat = new THREE.MeshPhysicalMaterial({
    color: BRAND_HEX.lightSurface,
    emissive: BRAND_HEX.primary,
    emissiveIntensity: 0.12,
    roughness: 0.1,
    metalness: 0.05,
    transparent: true,
    opacity: 0.0,
    clearcoat: 1.0,
  });
  const orbRingMat = new THREE.MeshStandardMaterial({
    color: BRAND_HEX.primaryHover,
    emissive: BRAND_HEX.primary,
    emissiveIntensity: 0.38,
    roughness: 0.22,
    metalness: 0.25,
    transparent: true,
    opacity: 0.0,
  });
  const orbCoreColors = [BRAND_HEX.primary, BRAND_HEX.warning, BRAND_HEX.success];
  materials.push(orbGlassMat, orbRingMat);

  const custodyGroups: THREE.Group[] = [];
  const custodyTargets: [THREE.Vector3, THREE.Vector3, THREE.Vector3] = [
    new THREE.Vector3(-2.6, 0.9, 0.6),
    new THREE.Vector3(2.7, 0.55, 0.8),
    new THREE.Vector3(0.1, -1.65, 1.35),
  ];

  for (let i = 0; i < 3; i += 1) {
    const pod = new THREE.Group();
    const glass = new THREE.Mesh(orbGeom, orbGlassMat);
    const halo = new THREE.Mesh(orbRingGeom, orbRingMat);
    halo.rotation.x = Math.PI * 0.42;
    const coreMat = new THREE.MeshStandardMaterial({
      color: orbCoreColors[i],
      emissive: orbCoreColors[i],
      emissiveIntensity: 0.35,
      roughness: 0.2,
      transparent: true,
      opacity: 0.0,
    });
    materials.push(coreMat);
    const core = new THREE.Mesh(orbCoreGeom, coreMat);
    pod.add(glass, halo, core);
    pod.userData.coreMat = coreMat;
    pod.position.copy(custodyTargets[i]);
    group.add(pod);
    custodyGroups.push(pod);
  }

  // 4. Dual-Scope Translucent Spherical Shield (Personal vs Family)
  const shieldGeom = new THREE.SphereGeometry(1.18, 36, 36);
  const shieldMat = new THREE.MeshPhysicalMaterial({
    color: BRAND_HEX.primaryHover,
    emissive: BRAND_HEX.primaryDeep,
    emissiveIntensity: 0.32,
    roughness: 0.08,
    metalness: 0.1,
    transparent: true,
    opacity: 0.0,
    clearcoat: 1.0,
    side: THREE.DoubleSide,
  });
  const shieldRingGeom = new THREE.TorusGeometry(1.24, 0.03, 14, 72);
  const shieldRingMat = new THREE.MeshStandardMaterial({
    color: BRAND_HEX.lightSurface,
    emissive: BRAND_HEX.primaryHover,
    emissiveIntensity: 0.45,
    transparent: true,
    opacity: 0.0,
  });
  const shieldGroup = new THREE.Group();
  const shieldMesh = new THREE.Mesh(shieldGeom, shieldMat);
  const shieldRing = new THREE.Mesh(shieldRingGeom, shieldRingMat);
  shieldRing.rotation.x = Math.PI * 0.48;
  shieldGroup.add(shieldMesh, shieldRing);
  const personalTarget = new THREE.Vector3(-2.35, 0.1, 0.55);
  shieldGroup.position.copy(personalTarget);
  group.add(shieldGroup);
  geometries.push(shieldGeom, shieldRingGeom);
  materials.push(shieldMat, shieldRingMat);

  // 5. Circular Imigongo Floor Halo beneath the bag
  const floorGeom = new THREE.CircleGeometry(3.4, 64);
  const floorMat = new THREE.MeshBasicMaterial({
    map: textures.floorHalo,
    transparent: true,
    opacity: initialTokens.floorHaloOpacity,
    depthWrite: false,
  });
  const floorMesh = new THREE.Mesh(floorGeom, floorMat);
  floorMesh.rotation.x = -Math.PI * 0.5;
  floorMesh.position.y = -1.78;
  group.add(floorMesh);
  geometries.push(floorGeom);
  materials.push(floorMat);

  return {
    group,
    custodyTargets,
    personalTarget,
    update: ({ time, bagPos, custodyOpacity, shieldOpacity, returnVortex, isMobile }) => {
      const spread = isMobile ? 0.72 : 1.0;

      // Orbiting round spheres
      for (const spec of orbitSpecs) {
        const a = spec.phase + time * spec.speed;
        const vortexPull = 1.0 + returnVortex * 0.18;
        const r = spec.radius * spread * vortexPull;
        spec.mesh.position.set(
          bagPos.x + Math.cos(a) * r,
          bagPos.y + spec.height + Math.sin(time * 1.4 + spec.phase) * spec.bobAmp,
          bagPos.z + Math.sin(a) * r * 0.85,
        );
      }

      // Concentric rings breathe around bag
      rings.forEach((ring, idx) => {
        ring.position.set(bagPos.x, bagPos.y - 0.1, bagPos.z);
        ring.rotation.z = time * (0.14 + idx * 0.05) * (idx % 2 === 0 ? 1 : -1);
        const expand = (1.0 + returnVortex * 0.22) * spread;
        ring.scale.setScalar(expand);
      });

      // Floor halo stays beneath the bag
      floorMesh.position.set(bagPos.x, bagPos.y - 1.62, bagPos.z);
      floorMesh.rotation.z = time * 0.08;
      floorMesh.scale.setScalar((1.0 + returnVortex * 0.34) * spread);

      // Three Custody Orbs
      const baseOffsets: [number, number, number][] = isMobile
        ? [
            [-1.55, 1.35, 0.3],
            [1.55, 1.1, 0.4],
            [0.0, -1.65, 0.8],
          ]
        : [
            [-2.65, 1.05, 0.55],
            [2.75, 0.65, 0.7],
            [0.15, -1.55, 1.25],
          ];

      orbGlassMat.opacity = custodyOpacity * 0.24;
      orbRingMat.opacity = custodyOpacity * 0.85;

      custodyGroups.forEach((pod, idx) => {
        const [ox, oy, oz] = baseOffsets[idx];
        const bob = Math.sin(time * 1.5 + idx * 2.1) * 0.12;
        custodyTargets[idx].set(bagPos.x + ox, bagPos.y + oy + bob, bagPos.z + oz);
        pod.position.copy(custodyTargets[idx]);
        pod.visible = custodyOpacity > 0.02;
        pod.scale.setScalar(0.55 + custodyOpacity * 0.45);
        pod.rotation.y = time * 0.5 + idx;
        const coreMat = pod.userData.coreMat as THREE.MeshStandardMaterial;
        coreMat.opacity = custodyOpacity * 0.92;
      });

      // Dual-scope Personal Dome Shield
      personalTarget.set(
        bagPos.x - (isMobile ? 1.35 : 2.65),
        bagPos.y + 0.15 + Math.sin(time * 1.2) * 0.08,
        bagPos.z + 0.4,
      );
      shieldGroup.position.copy(personalTarget);
      shieldGroup.visible = shieldOpacity > 0.02;
      shieldGroup.scale.setScalar(0.65 + shieldOpacity * 0.35);
      shieldGroup.rotation.y = time * 0.32;
      shieldMat.opacity = shieldOpacity * 0.22;
      shieldRingMat.opacity = shieldOpacity * 0.88;
    },
    applyTheme: (tokens) => {
      pearlSphereMat.color.setHex(tokens.pearlColor);
      ringMat.color.setHex(tokens.ringColor);
      ringMat.opacity = tokens.ringOpacity;
      floorMat.opacity = tokens.floorHaloOpacity;
    },
    dispose: () => {
      geometries.forEach((g) => g.dispose());
      materials.forEach((m) => m.dispose());
    },
  };
}
