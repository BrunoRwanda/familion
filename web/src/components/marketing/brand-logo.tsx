import * as React from "react";
import { cn } from "cn";

interface FamilionLionLogoProps {
  tone?: "light" | "dark";
  size?: number;
  className?: string;
}

/**
 * Finalized Familion Lion Logo mark:
 * - Dark Purple (Deep Royal Plum) on light backgrounds
 * - Sunflower Gold on dark backgrounds
 */
export function FamilionLionLogo({
  tone = "light",
  size = 32,
  className,
}: FamilionLionLogoProps) {
  const fillColor =
    tone === "light" ? "var(--editorial-plum)" : "var(--editorial-gold)";
  const cutoutColor =
    tone === "light" ? "var(--editorial-canvas)" : "var(--editorial-ink)";

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 96 96"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("shrink-0", className)}
      aria-hidden="true"
    >
      {/* Lion Mane Silhouette */}
      <path
        d="M48 8L57 13L67 10L72 19C79 20 84 26 83 34L89 44L82 47L87 58L80 62L81 73L73 74L68 85L61 81C57 86 52 89 48 91C44 89 39 86 35 81L28 85L23 74L15 73L16 62L9 58L14 47L7 44L13 34C12 26 17 20 24 19L29 10L39 13L48 8Z"
        fill={fillColor}
      />
      {/* Ears */}
      <path
        d="M21 31C19 25 23 20 30 23L32 27C27 29 24 31 23 35L21 31Z"
        fill={cutoutColor}
      />
      <path
        d="M75 31C77 25 73 20 66 23L64 27C69 29 72 31 73 35L75 31Z"
        fill={cutoutColor}
      />
      {/* Brow & Nose Bridge */}
      <path
        d="M31 39C36 37.5 41.5 39 42.5 44L41.5 53.5L48 59L54.5 53.5L53.5 44C54.5 39 60 37.5 65 39"
        stroke={cutoutColor}
        strokeWidth="4.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      {/* Nose */}
      <path d="M42 53.5H54L48 60.5L42 53.5Z" fill={cutoutColor} />
      {/* Eyes */}
      <circle cx="35.5" cy="46" r="3.4" fill={cutoutColor} />
      <circle cx="60.5" cy="46" r="3.4" fill={cutoutColor} />
      {/* Calm Mouth */}
      <path
        d="M48 59.5V65.5M38.5 65C41 68.5 45.5 68.5 48 65.5C50.5 68.5 55 68.5 57.5 65"
        stroke={cutoutColor}
        strokeWidth="4.4"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

interface FamilionBrandLockupProps {
  tone?: "light" | "dark";
  className?: string;
  logoSize?: number;
}

export function FamilionBrandLockup({
  tone = "light",
  className,
  logoSize = 32,
}: FamilionBrandLockupProps) {
  return (
    <span className={cn("inline-flex items-center gap-2.5 select-none", className)}>
      <FamilionLionLogo tone={tone} size={logoSize} />
      <span
        className={cn(
          "font-display-condensed text-2xl tracking-tight",
          tone === "light" ? "text-editorial-ink" : "text-editorial-paper"
        )}
      >
        FAMILION
      </span>
    </span>
  );
}
