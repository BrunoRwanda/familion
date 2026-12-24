import * as THREE from "three";

export interface Real3DBillOptions {
  width?: number;
  height?: number;
  thickness?: number;
  segmentsX?: number;
  segmentsY?: number;
  curveStrength?: number;
}

/**
 * Builds a true 3D double-sided curved Rwandan Franc banknote geometry.
 *
 * Material groups:
 * - Group 0: Front face (+Z) — Kinyarwanda obverse ("BANKI NKURU Y'U RWANDA")
 * - Group 1: Back face (-Z) — English reverse ("NATIONAL BANK OF RWANDA"),
 *   horizontally mirrored in UV space so rotating 180 deg around Y reads left-to-right
 *   and aligns the watermark & security thread in true physical registration.
 * - Group 2: Paper-thickness perimeter edges (top, bottom, left, right).
 */
export function createReal3DBillGeometry(
  options: Real3DBillOptions = {},
): THREE.BufferGeometry {
  const width = options.width ?? 0.94;
  const height = options.height ?? 0.47;
  const thickness = options.thickness ?? 0.0055;
  const segX = Math.max(2, options.segmentsX ?? 14);
  const segY = Math.max(1, options.segmentsY ?? 4);
  const curve = options.curveStrength ?? 0.036;
  const halfT = thickness * 0.5;

  const bendZ = (u: number, v: number): number => {
    const nx = u - 0.5;
    const ny = v - 0.5;
    return (
      Math.sin(nx * Math.PI * 1.45) * curve +
      Math.cos(ny * Math.PI) * curve * 0.28
    );
  };

  // Approximate surface normal from finite differences on bendZ
  const surfaceNormal = (u: number, v: number, sign: 1 | -1): [number, number, number] => {
    const eps = 0.002;
    const dzdu = (bendZ(u + eps, v) - bendZ(u - eps, v)) / (2 * eps * width);
    const dzdv = (bendZ(u, v + eps) - bendZ(u, v - eps)) / (2 * eps * height);
    const nx = -dzdu * sign;
    const ny = -dzdv * sign;
    const nz = sign;
    const len = Math.hypot(nx, ny, nz) || 1;
    return [nx / len, ny / len, nz / len];
  };

  const positions: number[] = [];
  const normals: number[] = [];
  const uvs: number[] = [];
  const indices: number[] = [];

  const cols = segX + 1;
  const rows = segY + 1;

  // --- Group 0: Front Face (+Z) ---
  const frontStartVertex = 0;
  for (let iy = 0; iy < rows; iy += 1) {
    const v = iy / segY;
    const y = (v - 0.5) * height;
    for (let ix = 0; ix < cols; ix += 1) {
      const u = ix / segX;
      const x = (u - 0.5) * width;
      const z = bendZ(u, v) + halfT;
      const [nx, ny, nz] = surfaceNormal(u, v, 1);
      positions.push(x, y, z);
      normals.push(nx, ny, nz);
      uvs.push(u, v);
    }
  }

  const frontIndexStart = indices.length;
  for (let iy = 0; iy < segY; iy += 1) {
    for (let ix = 0; ix < segX; ix += 1) {
      const a = frontStartVertex + iy * cols + ix;
      const b = a + 1;
      const d = a + cols;
      const c = d + 1;
      indices.push(a, b, d, b, c, d);
    }
  }
  const frontIndexCount = indices.length - frontIndexStart;

  // --- Group 1: Back Face (-Z) ---
  const backStartVertex = positions.length / 3;
  for (let iy = 0; iy < rows; iy += 1) {
    const v = iy / segY;
    const y = (v - 0.5) * height;
    for (let ix = 0; ix < cols; ix += 1) {
      const u = ix / segX;
      const x = (u - 0.5) * width;
      const z = bendZ(u, v) - halfT;
      const [nx, ny, nz] = surfaceNormal(u, v, -1);
      positions.push(x, y, z);
      normals.push(nx, ny, nz);
      // Mirror U horizontally so back text reads left-to-right when viewed from -Z
      uvs.push(1 - u, v);
    }
  }

  const backIndexStart = indices.length;
  for (let iy = 0; iy < segY; iy += 1) {
    for (let ix = 0; ix < segX; ix += 1) {
      const a = backStartVertex + iy * cols + ix;
      const b = a + 1;
      const d = a + cols;
      const c = d + 1;
      indices.push(a, d, b, b, d, c);
    }
  }
  const backIndexCount = indices.length - backIndexStart;

  // --- Group 2: Four Crisp Paper-Thickness Edges ---
  const edgeIndexStart = indices.length;

  const pushEdgeStrip = (
    steps: number,
    sample: (t: number) => { u: number; v: number },
    normal: [number, number, number],
    flipWinding: boolean,
  ) => {
    const base = positions.length / 3;
    for (let i = 0; i <= steps; i += 1) {
      const t = i / steps;
      const { u, v } = sample(t);
      const x = (u - 0.5) * width;
      const y = (v - 0.5) * height;
      const zCenter = bendZ(u, v);

      // Front rim vertex
      positions.push(x, y, zCenter + halfT);
      normals.push(normal[0], normal[1], normal[2]);
      uvs.push(t, 1);

      // Back rim vertex
      positions.push(x, y, zCenter - halfT);
      normals.push(normal[0], normal[1], normal[2]);
      uvs.push(t, 0);
    }

    for (let i = 0; i < steps; i += 1) {
      const a = base + i * 2;
      const b = a + 1;
      const c = a + 2;
      const d = a + 3;
      if (flipWinding) {
        indices.push(a, c, b, b, c, d);
      } else {
        indices.push(a, b, c, b, d, c);
      }
    }
  };

  // Top edge (+Y)
  pushEdgeStrip(segX, (t) => ({ u: t, v: 1 }), [0, 1, 0], false);
  // Bottom edge (-Y)
  pushEdgeStrip(segX, (t) => ({ u: t, v: 0 }), [0, -1, 0], true);
  // Right edge (+X)
  pushEdgeStrip(segY, (t) => ({ u: 1, v: t }), [1, 0, 0], true);
  // Left edge (-X)
  pushEdgeStrip(segY, (t) => ({ u: 0, v: t }), [-1, 0, 0], false);

  const edgeIndexCount = indices.length - edgeIndexStart;

  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
  geometry.setAttribute("normal", new THREE.Float32BufferAttribute(normals, 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute(uvs, 2));
  geometry.setIndex(indices);

  geometry.addGroup(frontIndexStart, frontIndexCount, 0);
  geometry.addGroup(backIndexStart, backIndexCount, 1);
  geometry.addGroup(edgeIndexStart, edgeIndexCount, 2);

  geometry.computeBoundingSphere();
  geometry.computeBoundingBox();
  return geometry;
}

export interface Real3DCoinOptions {
  radius?: number;
  thickness?: number;
  radialSegments?: number;
}

/**
 * Builds a true 3D bimetallic 100 RWF coin standing in the XY plane
 * with non-mirrored Obverse (+Z) and Reverse (-Z) faces and a reeded metallic rim.
 *
 * Material groups:
 * - Group 0: Cylindrical reeded metallic rim
 * - Group 1: Obverse face (+Z) — Rwanda Coat of Arms & "AMAFARANGA IJANA / 100"
 * - Group 2: Reverse face (-Z) — "100 FRW / BANKI NKURU Y'U RWANDA / 2007"
 */
export function createReal3DCoinGeometry(
  options: Real3DCoinOptions = {},
): THREE.BufferGeometry {
  const radius = options.radius ?? 0.22;
  const thickness = options.thickness ?? 0.036;
  const segs = Math.max(24, options.radialSegments ?? 64);
  const halfT = thickness * 0.5;
  const bevel = Math.min(thickness * 0.14, radius * 0.03);
  const innerRadius = radius - bevel;

  const positions: number[] = [];
  const normals: number[] = [];
  const uvs: number[] = [];
  const indices: number[] = [];

  // --- Group 0: Reeded Rim + Subtle Chamfered Edge ---
  const rimIndexStart = indices.length;
  const rimBase = positions.length / 3;
  for (let i = 0; i <= segs; i += 1) {
    const frac = i / segs;
    const angle = frac * Math.PI * 2;
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    // Subtle physical micro-reeding ridges on the coin edge
    const reed = 1 + Math.sin(angle * 48) * 0.0045;
    const rx = cos * radius * reed;
    const ry = sin * radius * reed;

    positions.push(rx, ry, halfT - bevel);
    normals.push(cos, sin, 0);
    uvs.push(frac * 6, 1);

    positions.push(rx, ry, -halfT + bevel);
    normals.push(cos, sin, 0);
    uvs.push(frac * 6, 0);
  }

  for (let i = 0; i < segs; i += 1) {
    const a = rimBase + i * 2;
    const b = a + 1;
    const c = a + 2;
    const d = a + 3;
    indices.push(a, b, c, b, d, c);
  }

  // Front beveled chamfer ring connecting (radius, +halfT-bevel) to (innerRadius, +halfT)
  const fBevelBase = positions.length / 3;
  for (let i = 0; i <= segs; i += 1) {
    const frac = i / segs;
    const angle = frac * Math.PI * 2;
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    const reed = 1 + Math.sin(angle * 48) * 0.0045;
    const nLen = Math.SQRT1_2;

    positions.push(cos * innerRadius, sin * innerRadius, halfT);
    normals.push(cos * nLen, sin * nLen, nLen);
    uvs.push(frac * 6, 1);

    positions.push(cos * radius * reed, sin * radius * reed, halfT - bevel);
    normals.push(cos * nLen, sin * nLen, nLen);
    uvs.push(frac * 6, 0.85);
  }
  for (let i = 0; i < segs; i += 1) {
    const a = fBevelBase + i * 2;
    const b = a + 1;
    const c = a + 2;
    const d = a + 3;
    indices.push(a, b, c, b, d, c);
  }

  // Back beveled chamfer ring connecting (radius, -halfT+bevel) to (innerRadius, -halfT)
  const bBevelBase = positions.length / 3;
  for (let i = 0; i <= segs; i += 1) {
    const frac = i / segs;
    const angle = frac * Math.PI * 2;
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    const reed = 1 + Math.sin(angle * 48) * 0.0045;
    const nLen = Math.SQRT1_2;

    positions.push(cos * radius * reed, sin * radius * reed, -halfT + bevel);
    normals.push(cos * nLen, sin * nLen, -nLen);
    uvs.push(frac * 6, 0.15);

    positions.push(cos * innerRadius, sin * innerRadius, -halfT);
    normals.push(cos * nLen, sin * nLen, -nLen);
    uvs.push(frac * 6, 0);
  }
  for (let i = 0; i < segs; i += 1) {
    const a = bBevelBase + i * 2;
    const b = a + 1;
    const c = a + 2;
    const d = a + 3;
    indices.push(a, b, c, b, d, c);
  }
  const rimIndexCount = indices.length - rimIndexStart;

  // --- Group 1: Obverse Face (+Z) ---
  const frontIndexStart = indices.length;
  const frontCenterIdx = positions.length / 3;
  positions.push(0, 0, halfT);
  normals.push(0, 0, 1);
  uvs.push(0.5, 0.5);

  const frontRingStart = positions.length / 3;
  for (let i = 0; i <= segs; i += 1) {
    const angle = (i / segs) * Math.PI * 2;
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    positions.push(cos * innerRadius, sin * innerRadius, halfT);
    normals.push(0, 0, 1);
    uvs.push(0.5 + 0.495 * cos, 0.5 + 0.495 * sin);
  }
  for (let i = 0; i < segs; i += 1) {
    indices.push(frontCenterIdx, frontRingStart + i, frontRingStart + i + 1);
  }
  const frontIndexCount = indices.length - frontIndexStart;

  // --- Group 2: Reverse Face (-Z) ---
  const backIndexStart = indices.length;
  const backCenterIdx = positions.length / 3;
  positions.push(0, 0, -halfT);
  normals.push(0, 0, -1);
  uvs.push(0.5, 0.5);

  const backRingStart = positions.length / 3;
  for (let i = 0; i <= segs; i += 1) {
    const angle = (i / segs) * Math.PI * 2;
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    positions.push(cos * innerRadius, sin * innerRadius, -halfT);
    normals.push(0, 0, -1);
    // Flip U horizontally so when viewed from -Z, text reads left-to-right upright
    uvs.push(0.5 - 0.495 * cos, 0.5 + 0.495 * sin);
  }
  for (let i = 0; i < segs; i += 1) {
    indices.push(backCenterIdx, backRingStart + i + 1, backRingStart + i);
  }
  const backIndexCount = indices.length - backIndexStart;

  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
  geometry.setAttribute("normal", new THREE.Float32BufferAttribute(normals, 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute(uvs, 2));
  geometry.setIndex(indices);

  geometry.addGroup(rimIndexStart, rimIndexCount, 0);
  geometry.addGroup(frontIndexStart, frontIndexCount, 1);
  geometry.addGroup(backIndexStart, backIndexCount, 2);

  geometry.computeBoundingSphere();
  geometry.computeBoundingBox();
  return geometry;
}

/**
 * Returns real physical aspect ratio proportions for each Rwandan Franc banknote
 * matching the authentic National Bank of Rwanda scans.
 */
export function getRwfBillDimensions(denom: 5000 | 2000 | 1000 | 500): {
  width: number;
  height: number;
} {
  switch (denom) {
    case 5000:
      return { width: 1.0, height: 0.495 };
    case 2000:
      return { width: 0.96, height: 0.488 };
    case 1000:
      return { width: 0.92, height: 0.472 };
    case 500:
      return { width: 0.88, height: 0.468 };
  }
}
