import { describe, expect, it } from "bun:test";
import {
  evaluateScrollTimeline,
  formatRwf,
  getActIndexForProgress,
} from "./scrollTimeline";

describe("scrollTimeline", () => {
  it("maps scroll progress cleanly across all 5 acts", () => {
    expect(getActIndexForProgress(0)).toBe(0);
    expect(getActIndexForProgress(0.25)).toBe(1);
    expect(getActIndexForProgress(0.48)).toBe(2);
    expect(getActIndexForProgress(0.66)).toBe(3);
    expect(getActIndexForProgress(0.95)).toBe(4);
  });

  it("releases RWF bills mid-scroll and swells the bag dramatically bigger at the finale", () => {
    const hero = evaluateScrollTimeline(0);
    const custody = evaluateScrollTimeline(0.35);
    const finale = evaluateScrollTimeline(1);

    // Money starts in the bag
    expect(hero.billOutflow).toBe(0);
    expect(hero.bagBalanceRwf).toBe(2_500_000);

    // Mid-scroll money flows out to custody pods & bag cinches slightly
    expect(custody.billOutflow).toBeGreaterThan(0.8);
    expect(custody.custodyOrbsOpacity).toBeGreaterThan(0.8);
    expect(custody.bagScale).toBeLessThan(hero.bagScale);
    expect(custody.bagBalanceRwf).toBeLessThan(hero.bagBalanceRwf);

    // Finale: money rushes back in and becomes visibly BIG in the bag
    expect(finale.returnVortex).toBe(1);
    expect(finale.bagScale).toBeGreaterThan(hero.bagScale * 1.35);
    expect(finale.bagBulge).toBeGreaterThan(hero.bagBulge);
    expect(finale.giantStackScale).toBeGreaterThan(hero.giantStackScale * 1.8);
    expect(finale.bagBalanceRwf).toBe(4_850_000);
  });

  it("always produces whole integer RWF amounts and clean formatting", () => {
    for (let step = 0; step <= 20; step += 1) {
      const frame = evaluateScrollTimeline(step / 20);
      expect(Number.isInteger(frame.bagBalanceRwf)).toBe(true);
      expect(Number.isInteger(frame.activeFlowRwf)).toBe(true);
      expect(frame.bagBalanceRwf).toBeGreaterThan(0);
    }

    expect(formatRwf(4_850_000)).toBe("4,850,000 RWF");
    expect(formatRwf(250_000)).toBe("250,000 RWF");
  });
});
