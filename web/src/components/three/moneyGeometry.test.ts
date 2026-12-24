import { describe, expect, it } from "bun:test";
import {
  createReal3DBillGeometry,
  createReal3DCoinGeometry,
  getRwfBillDimensions,
} from "./moneyGeometry";

describe("moneyGeometry (real 3D front & back RWF)", () => {
  it("builds a true 3D double-sided banknote with separate front, back, and paper edge groups", () => {
    const geom = createReal3DBillGeometry({
      width: 1.0,
      height: 0.5,
      thickness: 0.008,
      segmentsX: 8,
      segmentsY: 2,
      curveStrength: 0.04,
    });

    // Exactly 3 material groups: 0=Front, 1=Back, 2=Paper Edges
    expect(geom.groups.length).toBe(3);
    expect(geom.groups[0].materialIndex).toBe(0);
    expect(geom.groups[1].materialIndex).toBe(1);
    expect(geom.groups[2].materialIndex).toBe(2);
    expect(geom.groups[0].count).toBeGreaterThan(0);
    expect(geom.groups[1].count).toBe(geom.groups[0].count);
    expect(geom.groups[2].count).toBeGreaterThan(0);

    // Verify finite non-NaN geometry and positive Z thickness
    const pos = geom.attributes.position;
    const uv = geom.attributes.uv;
    let minZ = Infinity;
    let maxZ = -Infinity;
    for (let i = 0; i < pos.count; i += 1) {
      const z = pos.getZ(i);
      expect(Number.isFinite(pos.getX(i))).toBe(true);
      expect(Number.isFinite(pos.getY(i))).toBe(true);
      expect(Number.isFinite(z)).toBe(true);
      if (z < minZ) minZ = z;
      if (z > maxZ) maxZ = z;
    }
    expect(maxZ - minZ).toBeGreaterThan(0.008);

    // Front left-bottom vertex has u=0; corresponding back vertex at same (x,y) has u=1
    // so the reverse face reads left-to-right when rotated 180 deg around Y.
    const frontCount = 9 * 3;
    expect(uv.getX(0)).toBeCloseTo(0, 5);
    expect(uv.getX(frontCount)).toBeCloseTo(1, 5);
    expect(uv.getY(0)).toBeCloseTo(0, 5);
    expect(uv.getY(frontCount)).toBeCloseTo(0, 5);

    geom.dispose();
  });

  it("builds a true 3D bimetallic 100 RWF coin with reeded rim, obverse, and reverse groups", () => {
    const coin = createReal3DCoinGeometry({
      radius: 0.25,
      thickness: 0.04,
      radialSegments: 48,
    });

    expect(coin.groups.length).toBe(3);
    expect(coin.groups[0].materialIndex).toBe(0); // Reeded rim + bevels
    expect(coin.groups[1].materialIndex).toBe(1); // Obverse (+Z)
    expect(coin.groups[2].materialIndex).toBe(2); // Reverse (-Z)
    expect(coin.groups[1].count).toBe(48 * 3);
    expect(coin.groups[2].count).toBe(48 * 3);

    const pos = coin.attributes.position;
    let minZ = Infinity;
    let maxZ = -Infinity;
    for (let i = 0; i < pos.count; i += 1) {
      const z = pos.getZ(i);
      if (z < minZ) minZ = z;
      if (z > maxZ) maxZ = z;
    }
    expect(maxZ - minZ).toBeCloseTo(0.04, 4);
    coin.dispose();
  });

  it("provides authentic aspect ratios for all 4 Rwandan Franc banknotes", () => {
    for (const denom of [5000, 2000, 1000, 500] as const) {
      const dims = getRwfBillDimensions(denom);
      const ratio = dims.width / dims.height;
      expect(ratio).toBeGreaterThan(1.8);
      expect(ratio).toBeLessThan(2.15);
    }
  });
});
