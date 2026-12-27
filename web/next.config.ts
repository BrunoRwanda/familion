import fs from "node:fs";
import path from "node:path";
import type { NextConfig } from "next";

function loadLocalEnvOverrides(): Record<string, string> {
  const result: Record<string, string> = {};
  const candidates = [
    path.resolve(__dirname, "..", ".local.env"),
    path.resolve(__dirname, ".local.env"),
  ];

  for (const filePath of candidates) {
    if (!fs.existsSync(filePath)) continue;
    const raw = fs.readFileSync(filePath, "utf8");
    for (const line of raw.split(/\r?\n/)) {
      const trimmed = line.trim();
      if (!trimmed || trimmed.startsWith("#")) continue;
      const eqIdx = trimmed.indexOf("=");
      if (eqIdx <= 0) continue;
      const key = trimmed.slice(0, eqIdx).trim();
      let val = trimmed.slice(eqIdx + 1).trim();
      if (
        (val.startsWith('"') && val.endsWith('"')) ||
        (val.startsWith("'") && val.endsWith("'"))
      ) {
        val = val.slice(1, -1);
      }
      if (key.startsWith("NEXT_PUBLIC_") || key === "FAMILION_API_URL" || key === "PUBLIC_BASE_URL") {
        result[key] = val;
      }
    }
  }
  return result;
}

const nextConfig: NextConfig = {
  cacheComponents: true,
  partialPrefetching: true,
  env: loadLocalEnvOverrides(),
  turbopack: {
    root: path.resolve(__dirname, ".."),
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
