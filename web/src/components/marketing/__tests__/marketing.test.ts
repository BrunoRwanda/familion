import { describe, expect, it } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { getMarketingCopy, interpolate } from "@/lib/i18n";
import {
  deriveInviteCode,
  formatDigitsOnlyPhone,
} from "@/components/marketing/quick-start-modal";

const WEB_SRC_DIR = join(process.cwd(), "src");
const MARKETING_DIR = join(WEB_SRC_DIR, "components", "marketing");
const GLOBALS_CSS_PATH = join(WEB_SRC_DIR, "app", "globals.css");

function walkFiles(dir: string): string[] {
  const results: string[] = [];
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    const stat = statSync(full);
    if (stat.isDirectory()) {
      results.push(...walkFiles(full));
    } else if (full.endsWith(".ts") || full.endsWith(".tsx")) {
      results.push(full);
    }
  }
  return results;
}

describe("Familion Single-Page Marketing Site", () => {
  it("defines the Royal Purple & Sunflower Gold editorial tokens in globals.css", () => {
    const css = readFileSync(GLOBALS_CSS_PATH, "utf8").toLowerCase();
    const editorialTokens = [
      "#f4f2f8",
      "#09090b",
      "#3d2f60",
      "#2a2044",
      "#5e4b8b",
      "#ffc700",
      "#d1a00a",
      "#10b981",
      "#ef4444",
    ];
    for (const hex of editorialTokens) {
      expect(css).toContain(hex);
    }
  });

  it("loads complete bilingual (en & rw) marketing copy with exact section headlines", () => {
    const en = getMarketingCopy("en");
    const rw = getMarketingCopy("rw");

    expect(en.hero.headline_top).toBe("QUIT");
    expect(en.hero.headline_bottom).toBe("GUESSIN'.");
    expect(en.carousel.step0_word).toBe("POOL IT.");
    expect(en.carousel.step1_word).toBe("TRACK IT.");
    expect(en.carousel.step2_word).toBe("SETTLE IT.");
    expect(en.manifesto.headline_line1).toBe("SHARED WEALTH.");
    expect(en.manifesto.headline_line2).toBe("ZERO FAMILY DRAMA.");
    expect(en.onboarding.headline_line1).toBe("GET STARTED");
    expect(en.onboarding.headline_line2).toBe("IN MINUTES");
    expect(en.trust.headline_line1).toBe("BUILT FOR TRUST,");
    expect(en.trust.headline_line2).toBe("DESIGNED TO KEEP PRIVACY");
    expect(en.closing.giant_word).toBe("OWN IT.");

    expect(Object.keys(en)).toEqual(Object.keys(rw));
    for (const sectionKey of Object.keys(en) as Array<keyof typeof en>) {
      expect(Object.keys(en[sectionKey])).toEqual(Object.keys(rw[sectionKey]));
    }
  });

  it("enforces zero hardcoded hex colors, zero emojis, and <1,000 lines across marketing modules", () => {
    const files = walkFiles(MARKETING_DIR).filter(
      (f) => !f.includes("__tests__")
    );
    expect(files.length).toBeGreaterThanOrEqual(8);

    const hexPattern = /#[0-9a-fA-F]{3,8}\b/;
    const emojiPattern = /\p{Extended_Pictographic}/u;

    for (const file of files) {
      const content = readFileSync(file, "utf8");
      const lineCount = content.split("\n").length;
      expect(lineCount).toBeLessThan(1000);
      expect(hexPattern.test(content)).toBe(false);
      expect(emojiPattern.test(content)).toBe(false);
    }
  });

  it("formats digits-only phone numbers and generates 4-char invite codes for Quick-Start modal", () => {
    expect(formatDigitsOnlyPhone("788-123-456abc")).toBe("788 123 456");
    expect(formatDigitsOnlyPhone("78812")).toBe("788 12");

    const code = deriveInviteCode("+250788123456Mugisha Family Vault");
    expect(code).toHaveLength(4);
    expect(/^[A-Z2-9]{4}$/.test(code)).toBe(true);

    expect(
      interpolate("Launch Step {step} Now", { step: "02" })
    ).toBe("Launch Step 02 Now");
  });
});
