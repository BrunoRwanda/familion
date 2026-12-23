import * as THREE from "three";
import { BRAND_HEX } from "./palette";
import type { RwfTextureBundle } from "./rwfTextures";

export interface SculptedBagRig {
  group: THREE.Group;
  giantStackGroup: THREE.Group;
  sealMesh: THREE.Mesh;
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

function buildBagLatheGeometry(): THREE.LatheGeometry {
  // Profile from bottom center up to the flared drawstring collar
  const profilePoints: THREE.Vector2[] = [
    new THREE.Vector2(0.0, -1.35),
    new THREE.Vector2(0.46, -1.33),
    new THREE.Vector2(0.88, -1.16),
    new THREE.Vector2(1.18, -0.78),
    new THREE.Vector2(1.28, -0.26),
    new THREE.Vector2(1.22, 0.22),
    new THREE.Vector2(0.98, 0.62),
    new THREE.Vector2(0.66, 0.94),
    new THREE.Vector2(0.56, 1.08), // pinched neck
    new THREE.Vector2(0.72, 1.24), // flared ruffle collar
    new THREE.Vector2(0.94, 1.44),
    new THREE.Vector2(1.02, 1.56),
  ];

  const geom = new THREE.LatheGeometry(profilePoints, 72);
  const pos = geom.attributes.position;

  // Sculpt organic cloth pleats around the neck and scalloped top rim
  for (let i = 0; i < pos.count; i += 1) {
    const x = pos.getX(i);
    const y = pos.getY(i);
    const z = pos.getZ(i);
    const angle = Math.atan2(z, x);
    const radius = Math.hypot(x, z);

    if (y > 0.72 && radius > 0.05) {
      const collarFactor = THREE.MathUtils.clamp((y - 0.72) / 0.84, 0, 1);
      const pleat = Math.sin(angle * 10) * 0.07 * collarFactor;
      const microPleat = Math.cos(angle * 20) * 0.025 * collarFactor;
      const newRadius = radius + pleat + microPleat;
      pos.setX(i, Math.cos(angle) * newRadius);
      pos.setZ(i, Math.sin(angle) * newRadius);
      pos.setY(i, y + Math.sin(angle * 10) * 0.03 * collarFactor);
    } else if (y > -1.05 && y <= 0.72 && radius > 0.2) {
      // Gentle natural leather pillowing around belly
      const bellyMask = Math.exp(-Math.pow((y + 0.12) / 0.68, 2));
      const softFold = Math.sin(angle * 6) * 0.024 * bellyMask;
      const newRadius = radius + softFold;
      pos.setX(i, Math.cos(angle) * newRadius);
      pos.setZ(i, Math.sin(angle) * newRadius);
    }
  }

  geom.computeVertexNormals();
  return geom;
}

function buildCurvedGiantBundle(noteTexture: THREE.CanvasTexture): {
  group: THREE.Group;
  geometries: THREE.BufferGeometry[];
  materials: THREE.Material[];
} {
  const group = new THREE.Group();
  const geometries: THREE.BufferGeometry[] = [];
  const materials: THREE.Material[] = [];

  const noteMat = new THREE.MeshStandardMaterial({
    map: noteTexture,
    roughness: 0.36,
    metalness: 0.08,
  });
  const sideMat = new THREE.MeshStandardMaterial({
    color: BRAND_HEX.lightCanvas,
    roughness: 0.65,
    metalness: 0.04,
  });
  const strapMat = new THREE.MeshStandardMaterial({
    color: BRAND_HEX.lightSurface,
    emissive: BRAND_HEX.primaryHover,
    emissiveIntensity: 0.14,
    roughness: 0.35,
    metalness: 0.1,
  });
  materials.push(noteMat, sideMat, strapMat);

  const stackGeom = new THREE.BoxGeometry(1.16, 0.22, 0.58);
  const strapGeom = new THREE.BoxGeometry(0.24, 0.235, 0.6);
  geometries.push(stackGeom, strapGeom);

  // Create a lush 5-bundle crown that fans proudly out of the crimson bag
  const placements: Array<{
    pos: [number, number, number];
    rot: [number, number, number];
    scale: number;
  }> = [
    { pos: [0, 0.22, 0], rot: [0.06, 0.08, 0.02], scale: 1.08 },
    { pos: [-0.46, 0.12, 0.08], rot: [0.14, -0.35, 0.42], scale: 0.98 },
    { pos: [0.46, 0.14, -0.06], rot: [-0.1, 0.32, -0.4], scale: 0.98 },
    { pos: [-0.14, 0.36, -0.22], rot: [-0.34, 0.18, 0.16], scale: 0.94 },
    { pos: [0.18, 0.34, 0.24], rot: [0.34, -0.22, -0.15], scale: 0.96 },
  ];

  const boxMaterials = [sideMat, sideMat, noteMat, noteMat, sideMat, sideMat];

  for (const item of placements) {
    const holder = new THREE.Group();
    const bundle = new THREE.Mesh(stackGeom, boxMaterials);
    const strap = new THREE.Mesh(strapGeom, strapMat);
    holder.add(bundle, strap);
    holder.position.set(item.pos[0], item.pos[1], item.pos[2]);
    holder.rotation.set(item.rot[0], item.rot[1], item.rot[2]);
    holder.scale.setScalar(item.scale);
    group.add(holder);
  }

  return { group, geometries, materials };
}

export function createSculptedBagRig(textures: RwfTextureBundle): SculptedBagRig {
  const group = new THREE.Group();
  const geometries: THREE.BufferGeometry[] = [];
  const materials: THREE.Material[] = [];

  const shaderUniforms: BagShaderUniforms = {
    uTime: { value: 0 },
    uBulge: { value: 0.15 },
    uMouthOpen: { value: 0.1 },
  };

  // Sculpted crimson satin-leather bag exterior
  const bagGeom = buildBagLatheGeometry();
  const bagMat = new THREE.MeshPhysicalMaterial({
    color: BRAND_HEX.primary,
    emissive: BRAND_HEX.primaryDeep,
    emissiveIntensity: 0.28,
    roughness: 0.32,
    metalness: 0.06,
    clearcoat: 0.48,
    clearcoatRoughness: 0.28,
    bumpMap: textures.bagLeatherBump,
    bumpScale: 0.025,
    side: THREE.DoubleSide,
  });

  bagMat.onBeforeCompile = (shader) => {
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
        float bellyMask = exp(-pow((transformed.y + 0.18) / 0.72, 2.0));
        float breath = sin(uTime * 1.9) * 0.018;
        float swell = 1.0 + (uBulge * 0.28 + breath) * bellyMask;
        transformed.x *= swell;
        transformed.z *= swell;
        float mouthMask = smoothstep(0.95, 1.56, transformed.y);
        float flare = 1.0 + uMouthOpen * 0.32 * mouthMask;
        transformed.x *= flare;
        transformed.z *= flare;`,
      );
  };

  const bagMesh = new THREE.Mesh(bagGeom, bagMat);
  group.add(bagMesh);
  geometries.push(bagGeom);
  materials.push(bagMat);

  // Dark recessed interior shadow disc inside mouth
  const linerGeom = new THREE.CircleGeometry(0.62, 36);
  const linerMat = new THREE.MeshBasicMaterial({ color: BRAND_HEX.darkCanvas });
  const linerMesh = new THREE.Mesh(linerGeom, linerMat);
  linerMesh.rotation.x = -Math.PI * 0.5;
  linerMesh.position.y = 1.06;
  group.add(linerMesh);
  geometries.push(linerGeom);
  materials.push(linerMat);

  // Rounded crimson-gold drawstring cord wrapping the pinched neck
  const cordGeom = new THREE.TorusGeometry(0.62, 0.065, 20, 64);
  const cordMat = new THREE.MeshStandardMaterial({
    color: BRAND_HEX.lightCanvas,
    emissive: BRAND_HEX.primaryHover,
    emissiveIntensity: 0.16,
    roughness: 0.28,
    metalness: 0.35,
  });
  const cordMesh = new THREE.Mesh(cordGeom, cordMat);
  cordMesh.rotation.x = Math.PI * 0.5;
  cordMesh.position.y = 1.06;
  group.add(cordMesh);
  geometries.push(cordGeom);
  materials.push(cordMat);

  // Hanging twin rounded cord ties + round pearl clasps
  const claspGeom = new THREE.SphereGeometry(0.11, 24, 24);
  const claspMat = new THREE.MeshPhysicalMaterial({
    color: BRAND_HEX.primaryHover,
    emissive: BRAND_HEX.primaryDeep,
    emissiveIntensity: 0.22,
    roughness: 0.16,
    metalness: 0.2,
    clearcoat: 0.9,
  });
  geometries.push(claspGeom);
  materials.push(claspMat);

  for (const dir of [-1, 1]) {
    const curve = new THREE.CatmullRomCurve3([
      new THREE.Vector3(dir * 0.12, 1.05, 0.61),
      new THREE.Vector3(dir * 0.28, 0.72, 0.88),
      new THREE.Vector3(dir * 0.36, 0.42, 0.98),
    ]);
    const tubeGeom = new THREE.TubeGeometry(curve, 16, 0.032, 10, false);
    const tubeMesh = new THREE.Mesh(tubeGeom, cordMat);
    const claspMesh = new THREE.Mesh(claspGeom, claspMat);
    claspMesh.position.set(dir * 0.36, 0.39, 0.98);
    group.add(tubeMesh, claspMesh);
    geometries.push(tubeGeom);
  }

  // Front circular RWF embossed medallion
  const sealGeom = new THREE.CircleGeometry(0.42, 48);
  const sealMat = new THREE.MeshStandardMaterial({
    map: textures.bagSeal,
    transparent: true,
    roughness: 0.28,
    metalness: 0.18,
  });
  const sealMesh = new THREE.Mesh(sealGeom, sealMat);
  sealMesh.position.set(0, -0.18, 1.3);
  group.add(sealMesh);
  geometries.push(sealGeom);
  materials.push(sealMat);

  // Giant overflowing 5,000 FRW bundles inside the bag mouth
  const giantBundles = buildCurvedGiantBundle(textures.notes[5000]);
  giantBundles.group.position.set(0, 1.05, 0);
  group.add(giantBundles.group);
  geometries.push(...giantBundles.geometries);
  materials.push(...giantBundles.materials);

  return {
    group,
    giantStackGroup: giantBundles.group,
    sealMesh,
    update: ({ time, bulge, mouthOpen, giantStackReveal, giantStackScale }) => {
      shaderUniforms.uTime.value = time;
      shaderUniforms.uBulge.value = bulge;
      shaderUniforms.uMouthOpen.value = mouthOpen;

      // Push seal outward cleanly with the bag belly swell
      sealMesh.position.z = 1.29 + bulge * 0.35;

      // Giant RWF bundles rise out of the mouth & grow BIG in Act 5
      giantBundles.group.position.y = 0.82 + giantStackReveal * 0.62;
      giantBundles.group.scale.setScalar(Math.max(0.001, giantStackScale));
      giantBundles.group.rotation.y = time * 0.26;
      giantBundles.group.visible = giantStackScale > 0.05;
    },
    dispose: () => {
      geometries.forEach((g) => g.dispose());
      materials.forEach((m) => m.dispose());
    },
  };
}
