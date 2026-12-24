import * as THREE from "three";
import {
  createReal3DBillGeometry,
  createReal3DCoinGeometry,
  getRwfBillDimensions,
} from "./moneyGeometry";
import type { RwfMoneyMaterialPalette } from "./moneyMaterials";
import type { RwfDenomination, RwfTextureBundle } from "./rwfTextures";

export interface SculptedBagRig {
  group: THREE.Group;
  giantStackGroup: THREE.Group;
  update: (params: {
    time: number;
    bulge: number;
    mouthOpen: number;
    giantStackReveal: number;
    giantStackScale: number;
  }) => void;
  dispose: () => void;
}

interface BagShaderUniforms {
  uTime: { value: number };
  uBulge: { value: number };
  uMouthOpen: { value: number };
}

/**
 * Builds the plump, wide-bottomed woven burlap sack body matching the
 * natural hessian money bag silhouette with soft cloth folds & slouching creases.
 */
function buildBurlapSackBodyGeometry(): THREE.LatheGeometry {
  const profilePoints: THREE.Vector2[] = [
    new THREE.Vector2(0.0, -1.26),
    new THREE.Vector2(0.55, -1.25),
    new THREE.Vector2(1.06, -1.2),
    new THREE.Vector2(1.36, -1.04),
    new THREE.Vector2(1.44, -0.78),
    new THREE.Vector2(1.39, -0.44),
    new THREE.Vector2(1.29, -0.06),
    new THREE.Vector2(1.19, 0.3),
    new THREE.Vector2(1.1, 0.58), // neck beneath the rolled cuff
    new THREE.Vector2(1.04, 0.72), // inner lip transition
    new THREE.Vector2(0.96, 0.62), // inner wall descending into cavity
    new THREE.Vector2(0.92, 0.18),
  ];

  const geom = new THREE.LatheGeometry(profilePoints, 76);
  const pos = geom.attributes.position;

  for (let i = 0; i < pos.count; i += 1) {
    const x = pos.getX(i);
    const y = pos.getY(i);
    const z = pos.getZ(i);
    const angle = Math.atan2(z, x);
    const radius = Math.hypot(x, z);

    if (radius > 0.15 && y > -1.22) {
      // Soft heavy-cloth slumping folds around the lower & mid belly
      const bodyMask = Math.exp(-Math.pow((y + 0.32) / 0.72, 2));
      const softCrease =
        Math.sin(angle * 5 + 0.4) * 0.045 * bodyMask +
        Math.cos(angle * 9 - 0.6) * 0.022 * bodyMask;

      // Subtle cloth gathering beneath the rolled burlap collar
      const neckMask = Math.exp(-Math.pow((y - 0.48) / 0.28, 2));
      const neckGather =
        Math.sin(angle * 11 + 1.1) * 0.028 * neckMask +
        Math.cos(angle * 17) * 0.012 * neckMask;

      // Slight organic asymmetry so the sack feels genuinely hand-filled
      const asym = Math.cos(angle * 2 + 0.5) * 0.032 * bodyMask;

      const nextR = radius + softCrease + neckGather + asym;
      pos.setX(i, Math.cos(angle) * nextR);
      pos.setZ(i, Math.sin(angle) * nextR);
    }
  }

  geom.computeVertexNormals();
  return geom;
}

/**
 * Builds the signature thick rolled-over burlap cuff collar around the open mouth.
 */
function buildRolledCuffGeometry(): THREE.BufferGeometry {
  const torus = new THREE.TorusGeometry(1.16, 0.255, 28, 84);
  // Orient horizontally around the Y axis
  torus.rotateX(Math.PI * 0.5);

  const pos = torus.attributes.position;
  for (let i = 0; i < pos.count; i += 1) {
    const x = pos.getX(i);
    const y = pos.getY(i);
    const z = pos.getZ(i);
    const angle = Math.atan2(z, x);
    const radius = Math.hypot(x, z);

    // Slightly flatter cushiony vertical profile + soft organic woven gathers
    const gatherWave =
      Math.sin(angle * 7 + 0.3) * 0.034 +
      Math.cos(angle * 13 - 0.5) * 0.015;
    const heightWave =
      Math.sin(angle * 4 - 0.2) * 0.042 +
      Math.cos(angle * 9) * 0.016;

    const scaledY = y * 0.86 + heightWave;
    const radialScale = radius > 0.001 ? (radius + gatherWave) / radius : 1;
    pos.setXYZ(i, x * radialScale, scaledY, z * radialScale);
  }

  // Tile UVs nicely along the rolled fabric ring
  const uv = torus.attributes.uv;
  for (let i = 0; i < uv.count; i += 1) {
    uv.setXY(i, uv.getX(i) * 2.4, uv.getY(i) * 0.55);
  }

  torus.computeVertexNormals();
  return torus;
}

interface BundleMeshFactory {
  createBundle: (denom: RwfDenomination, scale?: number) => THREE.Group;
}

function createBundleFactory(
  moneyMats: RwfMoneyMaterialPalette,
  geometries: THREE.BufferGeometry[],
): BundleMeshFactory {
  const stackGeomByDenom = {} as Record<RwfDenomination, THREE.BoxGeometry>;
  const strapGeomByDenom = {} as Record<RwfDenomination, THREE.BoxGeometry>;

  const denoms: RwfDenomination[] = [5000, 2000, 1000, 500];
  for (const denom of denoms) {
    const dims = getRwfBillDimensions(denom);
    const stackGeom = new THREE.BoxGeometry(dims.width, 0.155, dims.height);
    const strapGeom = new THREE.BoxGeometry(dims.width * 0.2, 0.163, dims.height + 0.012);
    geometries.push(stackGeom, strapGeom);
    stackGeomByDenom[denom] = stackGeom;
    strapGeomByDenom[denom] = strapGeom;
  }

  return {
    createBundle: (denom, scale = 1) => {
      const holder = new THREE.Group();
      const brick = new THREE.Mesh(stackGeomByDenom[denom], moneyMats.bundles[denom]);
      const strap = new THREE.Mesh(strapGeomByDenom[denom], moneyMats.strap);
      holder.add(brick, strap);
      holder.scale.setScalar(scale);
      return holder;
    },
  };
}

/**
 * Builds the lush overflowing crown of real 3D front-and-back RWF banknotes
 * emerging from inside the rolled burlap collar, mirroring the reference composition:
 * - 5,000 RWF (pink) fanned across left & center
 * - 2,000 RWF (violet) center-front & upper-left
 * - 1,000 RWF (cyan) upper-right & mid-right
 * - 500 RWF (warm ochre/green) fanned & stacked along right rim
 */
function buildOverflowingMoneyCrown(
  moneyMats: RwfMoneyMaterialPalette,
  bundles: BundleMeshFactory,
  billGeoms: Record<RwfDenomination, THREE.BufferGeometry>,
  coinGeom: THREE.BufferGeometry,
): THREE.Group {
  const crown = new THREE.Group();

  // Individual fanned & slightly curved 3D double-sided banknotes sticking out of the mouth
  const fanBills: Array<{
    denom: RwfDenomination;
    pos: [number, number, number];
    rot: [number, number, number];
    scale: number;
  }> = [
    // Front showcase notes (hero composition matching photo)
    { denom: 5000, pos: [-0.22, 0.42, 0.36], rot: [-0.14, 0.16, 0.34], scale: 1.08 },
    { denom: 2000, pos: [-0.04, 0.22, 0.56], rot: [-0.18, 0.08, 0.42], scale: 1.06 },
    { denom: 5000, pos: [-0.56, 0.36, 0.16], rot: [-0.08, 0.34, 0.72], scale: 1.02 },
    { denom: 5000, pos: [-0.74, 0.26, -0.02], rot: [-0.05, 0.46, 0.96], scale: 0.98 },
    { denom: 2000, pos: [-0.36, 0.64, -0.08], rot: [-0.08, 0.12, 1.32], scale: 1.02 },
    { denom: 5000, pos: [0.06, 0.68, -0.14], rot: [-0.06, -0.08, 1.54], scale: 1.04 },
    { denom: 1000, pos: [0.36, 0.62, -0.08], rot: [-0.08, -0.26, 0.94], scale: 1.02 },
    { denom: 500, pos: [0.56, 0.48, 0.08], rot: [-0.12, -0.32, 0.62], scale: 1.02 },
    { denom: 1000, pos: [0.48, 0.28, 0.38], rot: [-0.16, -0.22, 0.26], scale: 1.05 },
    { denom: 500, pos: [0.76, 0.28, 0.14], rot: [-0.12, -0.46, 0.56], scale: 1.0 },

    // Rear-facing & back-layer fanned notes so 360-degree viewing shows both fronts & backs!
    { denom: 5000, pos: [0.16, 0.48, -0.38], rot: [0.16, Math.PI - 0.18, -0.36], scale: 1.06 },
    { denom: 2000, pos: [-0.26, 0.4, -0.44], rot: [0.18, Math.PI + 0.22, -0.44], scale: 1.04 },
    { denom: 1000, pos: [-0.58, 0.3, -0.34], rot: [0.12, Math.PI + 0.48, -0.62], scale: 1.0 },
    { denom: 500, pos: [0.54, 0.34, -0.36], rot: [0.14, Math.PI - 0.42, -0.52], scale: 1.0 },
    { denom: 5000, pos: [-0.12, 0.58, -0.26], rot: [0.1, Math.PI + 0.06, -1.25], scale: 1.02 },
    { denom: 2000, pos: [0.34, 0.44, -0.24], rot: [0.14, Math.PI - 0.28, -0.82], scale: 1.0 },
  ];

  for (const spec of fanBills) {
    const mesh = new THREE.Mesh(billGeoms[spec.denom], moneyMats.notes[spec.denom]);
    mesh.position.set(spec.pos[0], spec.pos[1], spec.pos[2]);
    mesh.rotation.set(spec.rot[0], spec.rot[1], spec.rot[2]);
    mesh.scale.setScalar(spec.scale);
    crown.add(mesh);
  }

  // Thick packed RWF brick stacks tucked deeply inside the burlap collar
  const innerBundles: Array<{
    denom: RwfDenomination;
    pos: [number, number, number];
    rot: [number, number, number];
    scale: number;
  }> = [
    { denom: 500, pos: [0.58, 0.06, 0.16], rot: [0.22, -0.48, -0.46], scale: 0.92 },
    { denom: 1000, pos: [0.24, 0.04, 0.34], rot: [0.28, -0.22, -0.18], scale: 0.9 },
    { denom: 2000, pos: [-0.34, 0.02, 0.26], rot: [0.24, 0.32, 0.28], scale: 0.94 },
    { denom: 5000, pos: [-0.08, 0.14, -0.18], rot: [-0.26, 0.12, 0.14], scale: 0.96 },
  ];

  for (const item of innerBundles) {
    const b = bundles.createBundle(item.denom, item.scale);
    b.position.set(item.pos[0], item.pos[1], item.pos[2]);
    b.rotation.set(item.rot[0], item.rot[1], item.rot[2]);
    crown.add(b);
  }

  // Glinting 100 RWF coins nestled right among the packed notes at the rim
  const rimCoins: Array<{ pos: [number, number, number]; rot: [number, number, number] }> = [
    { pos: [-0.66, 0.12, 0.56], rot: [-0.45, 0.4, 0.2] },
    { pos: [0.68, 0.1, 0.52], rot: [-0.52, -0.5, -0.18] },
    { pos: [0.14, 0.18, -0.62], rot: [0.42, Math.PI + 0.3, 0.15] },
  ];
  for (const c of rimCoins) {
    const coin = new THREE.Mesh(coinGeom, moneyMats.coin100);
    coin.position.set(c.pos[0], c.pos[1], c.pos[2]);
    coin.rotation.set(c.rot[0], c.rot[1], c.rot[2]);
    coin.scale.setScalar(0.86);
    crown.add(coin);
  }

  return crown;
}

/**
 * Builds the banded RWF banknote stacks, loose notes, and 100 RWF coins
 * resting around the base of the burlap sack just like the user's photo.
 */
function buildBaseMoneyStacks(
  moneyMats: RwfMoneyMaterialPalette,
  bundles: BundleMeshFactory,
  billGeoms: Record<RwfDenomination, THREE.BufferGeometry>,
  coinGeom: THREE.BufferGeometry,
): THREE.Group {
  const baseGroup = new THREE.Group();
  const floorY = -1.24;

  // Front-left: 2-high 5,000 RWF pink stack slightly behind a 2-high 2,000 RWF purple stack
  const leftPink1 = bundles.createBundle(5000, 0.88);
  leftPink1.position.set(-1.62, floorY + 0.07, 0.22);
  leftPink1.rotation.set(0, 0.38, 0);

  const leftPink2 = bundles.createBundle(5000, 0.88);
  leftPink2.position.set(-1.6, floorY + 0.205, 0.24);
  leftPink2.rotation.set(0, 0.32, 0);

  const leftPurple1 = bundles.createBundle(2000, 0.9);
  leftPurple1.position.set(-1.54, floorY + 0.07, 0.84);
  leftPurple1.rotation.set(0, 0.64, 0);

  const leftPurple2 = bundles.createBundle(2000, 0.9);
  leftPurple2.position.set(-1.52, floorY + 0.205, 0.82);
  leftPurple2.rotation.set(0, 0.58, 0);

  baseGroup.add(leftPink1, leftPink2, leftPurple1, leftPurple2);

  // Front-right: 4-high staggered 2,000 RWF purple tower (matching reference right stack!)
  for (let i = 0; i < 4; i += 1) {
    const b = bundles.createBundle(2000, 0.9);
    b.position.set(
      1.54 + (i % 2 === 0 ? 0.02 : -0.02),
      floorY + 0.07 + i * 0.138,
      0.66 + (i % 2 === 0 ? -0.015 : 0.02),
    );
    b.rotation.set(0, -0.52 + (i - 1.5) * 0.055, 0);
    baseGroup.add(b);
  }

  // Loose 2,000 RWF notes resting casually on the floor in front-right (1 front-up, 1 back-up)
  const looseFront = new THREE.Mesh(billGeoms[2000], moneyMats.notes[2000]);
  looseFront.position.set(1.06, floorY + 0.024, 1.18);
  looseFront.rotation.set(-Math.PI * 0.5, 0.02, -0.46);
  looseFront.scale.setScalar(0.68);

  const looseBack = new THREE.Mesh(billGeoms[2000], moneyMats.notes[2000]);
  looseBack.position.set(1.38, floorY + 0.032, 1.24);
  looseBack.rotation.set(Math.PI * 0.5, -0.03, 0.34);
  looseBack.scale.setScalar(0.66);
  baseGroup.add(looseFront, looseBack);

  // Rear-left & rear-right: 1,000 RWF (cyan) & 500 RWF (ochre) bundles for rich 360-deg detail
  const rearCyan1 = bundles.createBundle(1000, 0.88);
  rearCyan1.position.set(1.48, floorY + 0.07, -0.78);
  rearCyan1.rotation.set(0, -2.25, 0);

  const rearCyan2 = bundles.createBundle(1000, 0.88);
  rearCyan2.position.set(1.46, floorY + 0.205, -0.76);
  rearCyan2.rotation.set(0, -2.18, 0);

  const rearOchre1 = bundles.createBundle(500, 0.88);
  rearOchre1.position.set(-1.44, floorY + 0.07, -0.84);
  rearOchre1.rotation.set(0, 2.38, 0);

  const rearOchre2 = bundles.createBundle(500, 0.88);
  rearOchre2.position.set(-1.42, floorY + 0.205, -0.82);
  rearOchre2.rotation.set(0, 2.46, 0);

  baseGroup.add(rearCyan1, rearCyan2, rearOchre1, rearOchre2);

  // Small cluster of real 100 RWF bimetallic coins resting on the ground beside the bag
  const floorCoins: Array<{
    pos: [number, number, number];
    rot: [number, number, number];
  }> = [
    { pos: [-0.88, floorY + 0.018, 1.38], rot: [-Math.PI * 0.5, 0, 0.4] }, // Obverse up
    { pos: [-0.62, floorY + 0.018, 1.48], rot: [Math.PI * 0.5, 0, -0.3] }, // Reverse up (100 FRW)
    { pos: [-0.75, floorY + 0.052, 1.43], rot: [-Math.PI * 0.5 + 0.22, 0.14, 0.9] }, // Leaning
    { pos: [0.68, floorY + 0.018, 1.34], rot: [Math.PI * 0.5, 0, 0.25] }, // Reverse up
    { pos: [0.46, floorY + 0.018, 1.44], rot: [-Math.PI * 0.5, 0, -0.5] }, // Obverse up
  ];
  for (const spec of floorCoins) {
    const coin = new THREE.Mesh(coinGeom, moneyMats.coin100);
    coin.position.set(spec.pos[0], spec.pos[1], spec.pos[2]);
    coin.rotation.set(spec.rot[0], spec.rot[1], spec.rot[2]);
    coin.scale.setScalar(0.82);
    baseGroup.add(coin);
  }

  return baseGroup;
}

/**
 * Builds the towering multi-denomination finale stack that rises proudly
 * out of the burlap sack in Act 5 as pooled family funds grow BIG.
 */
function buildFinaleRisingBundles(bundles: BundleMeshFactory): THREE.Group {
  const stackGroup = new THREE.Group();
  const placements: Array<{
    denom: RwfDenomination;
    pos: [number, number, number];
    rot: [number, number, number];
    scale: number;
  }> = [
    { denom: 5000, pos: [0, 0.34, 0], rot: [0.06, 0.12, 0.04], scale: 1.06 },
    { denom: 5000, pos: [-0.46, 0.22, 0.12], rot: [0.16, -0.34, 0.38], scale: 0.96 },
    { denom: 2000, pos: [0.46, 0.24, -0.06], rot: [-0.12, 0.32, -0.36], scale: 0.96 },
    { denom: 1000, pos: [-0.14, 0.46, -0.26], rot: [-0.32, 0.18, 0.16], scale: 0.92 },
    { denom: 500, pos: [0.2, 0.44, 0.26], rot: [0.3, -0.22, -0.14], scale: 0.92 },
  ];

  for (const item of placements) {
    const b = bundles.createBundle(item.denom, item.scale);
    b.position.set(item.pos[0], item.pos[1], item.pos[2]);
    b.rotation.set(item.rot[0], item.rot[1], item.rot[2]);
    stackGroup.add(b);
  }

  return stackGroup;
}

export function createSculptedBagRig(
  textures: RwfTextureBundle,
  moneyMats: RwfMoneyMaterialPalette,
): SculptedBagRig {
  const group = new THREE.Group();
  const geometries: THREE.BufferGeometry[] = [];
  const materials: THREE.Material[] = [];

  const shaderUniforms: BagShaderUniforms = {
    uTime: { value: 0 },
    uBulge: { value: 0.25 },
    uMouthOpen: { value: 0.2 },
  };

  // Woven natural burlap PBR material with subtle organic bulge shader
  const burlapMat = new THREE.MeshStandardMaterial({
    map: textures.burlap.map,
    bumpMap: textures.burlap.bumpMap,
    bumpScale: 0.065,
    roughnessMap: textures.burlap.roughnessMap,
    roughness: 0.94,
    metalness: 0.02,
    side: THREE.DoubleSide,
  });

  burlapMat.onBeforeCompile = (shader) => {
    shader.uniforms.uTime = shaderUniforms.uTime;
    shader.uniforms.uBulge = shaderUniforms.uBulge;
    shader.uniforms.uMouthOpen = shaderUniforms.uMouthOpen;

    shader.vertexShader = shader.vertexShader
      .replace(
        "#include <common>",
        `#include <common>
        uniform float uTime;
        uniform float uBulge;
        uniform float uMouthOpen;`,
      )
      .replace(
        "#include <begin_vertex>",
        `#include <begin_vertex>
        float bellyMask = exp(-pow((transformed.y + 0.42) / 0.68, 2.0));
        float breath = sin(uTime * 1.75) * 0.014;
        float swell = 1.0 + (uBulge * 0.18 + breath) * bellyMask;
        transformed.x *= swell;
        transformed.z *= swell;
        float mouthMask = smoothstep(0.32, 0.85, transformed.y);
        float flare = 1.0 + uMouthOpen * 0.12 * mouthMask;
        transformed.x *= flare;
        transformed.z *= flare;`,
      );
  };
  materials.push(burlapMat);

  // 1. Woven Burlap Sack Body
  const sackBodyGeom = buildBurlapSackBodyGeometry();
  const sackBodyMesh = new THREE.Mesh(sackBodyGeom, burlapMat);
  group.add(sackBodyMesh);
  geometries.push(sackBodyGeom);

  // 2. Plump Rolled Burlap Cuff Collar
  const cuffGeom = buildRolledCuffGeometry();
  const cuffMat = new THREE.MeshStandardMaterial({
    map: textures.burlap.map,
    bumpMap: textures.burlap.bumpMap,
    bumpScale: 0.072,
    roughnessMap: textures.burlap.roughnessMap,
    roughness: 0.92,
    metalness: 0.02,
    color: 0xf4e4cb, // slightly sunlit warmer rolled rim highlight like photo
  });
  const cuffMesh = new THREE.Mesh(cuffGeom, cuffMat);
  cuffMesh.position.y = 0.68;
  group.add(cuffMesh);
  geometries.push(cuffGeom);
  materials.push(cuffMat);

  // 3. Recessed Dark Woven Interior Shadow Disc inside the bag mouth
  const innerShadowGeom = new THREE.CircleGeometry(1.02, 40);
  const innerShadowMat = new THREE.MeshStandardMaterial({
    color: 0x24170c,
    roughness: 1.0,
    metalness: 0.0,
  });
  const innerShadowMesh = new THREE.Mesh(innerShadowGeom, innerShadowMat);
  innerShadowMesh.rotation.x = -Math.PI * 0.5;
  innerShadowMesh.position.y = 0.32;
  group.add(innerShadowMesh);
  geometries.push(innerShadowGeom);
  materials.push(innerShadowMat);

  // 4. Shared true 3D bill & coin geometries for the bag's packed money
  const billGeoms = {} as Record<RwfDenomination, THREE.BufferGeometry>;
  const denoms: RwfDenomination[] = [5000, 2000, 1000, 500];
  for (const denom of denoms) {
    const dims = getRwfBillDimensions(denom);
    const geom = createReal3DBillGeometry({
      width: dims.width,
      height: dims.height,
      thickness: 0.006,
      segmentsX: 12,
      segmentsY: 3,
      curveStrength: 0.028,
    });
    billGeoms[denom] = geom;
    geometries.push(geom);
  }

  const coinGeom = createReal3DCoinGeometry({ radius: 0.19, thickness: 0.032, radialSegments: 48 });
  geometries.push(coinGeom);

  const bundleFactory = createBundleFactory(moneyMats, geometries);

  // 5. Lush Overflowing Real RWF Banknotes inside & emerging from the rolled burlap mouth
  const overflowingCrown = buildOverflowingMoneyCrown(
    moneyMats,
    bundleFactory,
    billGeoms,
    coinGeom,
  );
  overflowingCrown.position.y = 0.66;
  group.add(overflowingCrown);

  // 6. Stacked Banded RWF Bundles, Loose Notes & 100 RWF Coins resting around the base
  const baseStacks = buildBaseMoneyStacks(
    moneyMats,
    bundleFactory,
    billGeoms,
    coinGeom,
  );
  group.add(baseStacks);

  // 7. Act 5 Finale Rising Bundles (rises higher as money rushes back into the bag)
  const giantStackGroup = buildFinaleRisingBundles(bundleFactory);
  giantStackGroup.position.set(0, 0.84, 0);
  group.add(giantStackGroup);

  return {
    group,
    giantStackGroup,
    update: ({ time, bulge, mouthOpen, giantStackReveal, giantStackScale }) => {
      shaderUniforms.uTime.value = time;
      shaderUniforms.uBulge.value = bulge;
      shaderUniforms.uMouthOpen.value = mouthOpen;

      // Subtle cuff flare synchronized with mouthOpen
      const cuffScale = 1.0 + mouthOpen * 0.08;
      cuffMesh.scale.set(cuffScale, 1.0 + bulge * 0.04, cuffScale);

      // Overflowing crown gently breathes & rises slightly fuller when bag fills up
      overflowingCrown.position.y = 0.62 + bulge * 0.14;
      const crownScale = 0.94 + bulge * 0.16;
      overflowingCrown.scale.setScalar(crownScale);

      // Act 5 rising stacked bundles emerge dramatically above the crown
      giantStackGroup.position.y = 0.66 + giantStackReveal * 0.56;
      const extraStack = Math.max(0.001, (giantStackScale - 0.62) * 1.12);
      giantStackGroup.scale.setScalar(extraStack);
      giantStackGroup.rotation.y = time * 0.22;
      giantStackGroup.visible = extraStack > 0.08;
    },
    dispose: () => {
      geometries.forEach((g) => g.dispose());
      materials.forEach((m) => m.dispose());
    },
  };
}
