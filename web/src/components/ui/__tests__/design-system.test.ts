import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { badgeVariants } from "../badge";
import { buttonVariants } from "../button";

const GLOBALS_CSS_PATH = join(process.cwd(), "src", "app", "globals.css");

describe("Familion Royal Purple & Gold Design System", () => {
  it("imports @ui-sdk/core/layer.css and shadcn/tailwind.css for interactive variants", () => {
    const css = readFileSync(GLOBALS_CSS_PATH, "utf8");
    expect(css).toContain('@import "@ui-sdk/core/layer.css";');
    expect(css).toContain('@import "shadcn/tailwind.css";');
    expect(css).toContain("@custom-variant data-selected");
    expect(css).toContain("@custom-variant data-pressed");
  });

  it("defines all 10 Royal Purple & Gold brand tokens plus semantic status tokens", () => {
    const css = readFileSync(GLOBALS_CSS_PATH, "utf8").toLowerCase();
    const requiredTokens = [
      "#0b090a",
      "#161a1d",
      "#362958",
      "#4e3d7a",
      "#634f96",
      "#7862b0",
      "#ffc607",
      "#b1a7a6",
      "#d3d3d3",
      "#f5f3f4",
      "#ffffff",
      "#2a9d8f",
      "#e76f51",
      "#e5383b",
    ];
    for (const hex of requiredTokens) {
      expect(css).toContain(hex);
    }
  });

  it("generates Royal Purple primary and Royal Gold accent button variants", () => {
    const primaryClasses = buttonVariants({ variant: "default", size: "default" });
    const goldClasses = buttonVariants({ variant: "gold", size: "lg" });
    expect(primaryClasses).toContain("bg-primary");
    expect(primaryClasses).toContain("hover:bg-primary-hover");
    expect(goldClasses).toContain("bg-secondary");
    expect(goldClasses).toContain("h-10");
  });

  it("generates semantic badge variants for ledger status pills", () => {
    expect(badgeVariants({ variant: "gold" })).toContain("border-secondary/45");
    expect(badgeVariants({ variant: "success" })).toContain("text-success");
    expect(badgeVariants({ variant: "warning" })).toContain("text-warning");
    expect(badgeVariants({ variant: "destructive" })).toContain("text-destructive");
  });
});
