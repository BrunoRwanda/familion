import * as React from "react";
import { cn } from "cn";

interface LionCrestMarkProps {
  className?: string;
  size?: number;
}

/**
 * Geometric Royal Purple & Sunflower Gold Lion Crest vector mark
 * built strictly from Familion semantic editorial palette tokens.
 */
export function LionCrestMark({ className, size = 38 }: LionCrestMarkProps) {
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
      {/* Outer Geometric Mane Crest */}
      <path
        d="M48 8L57 13L67 10L72 19C79 20 84 26 83 34L89 44L82 47L87 58L80 62L81 73L73 74L68 85L61 81C57 86 52 89 48 91C44 89 39 86 35 81L28 85L23 74L15 73L16 62L9 58L14 47L7 44L13 34C12 26 17 20 24 19L29 10L39 13L48 8Z"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-plum)"
        strokeWidth="5.5"
        strokeLinejoin="round"
      />
      {/* Left & Right Rounded Ears */}
      <path
        d="M20 31C18 24 23 19 30 22L32 26C26 28 23 31 22 35L20 31Z"
        fill="var(--editorial-plum)"
      />
      <path
        d="M76 31C78 24 73 19 66 22L64 26C70 28 73 31 74 35L76 31Z"
        fill="var(--editorial-plum)"
      />
      {/* Subtle 3D Mustache / Mane Inner Highlight */}
      <path
        d="M31 24C39 19 57 19 65 24"
        stroke="var(--editorial-paper)"
        strokeWidth="2.5"
        strokeLinecap="round"
        opacity="0.55"
      />
      {/* Confident Geometric Brow & Nose Bridge */}
      <path
        d="M31 39C36 37.5 41.5 39 42.5 44L41.5 53.5L48 59L54.5 53.5L53.5 44C54.5 39 60 37.5 65 39"
        stroke="var(--editorial-plum)"
        strokeWidth="4.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      {/* Geometric Lion Nose */}
      <path
        d="M42 53.5H54L48 60.5L42 53.5Z"
        fill="var(--editorial-plum)"
      />
      {/* Eyes */}
      <circle cx="35.5" cy="46" r="3.4" fill="var(--editorial-plum)" />
      <circle cx="60.5" cy="46" r="3.4" fill="var(--editorial-plum)" />
      {/* Warm Confident Smile */}
      <path
        d="M48 59.5V65.5M38.5 65C41 68.5 45.5 68.5 48 65.5C50.5 68.5 55 68.5 57.5 65"
        stroke="var(--editorial-plum)"
        strokeWidth="4.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

interface FamilionWordmarkProps {
  tone?: "light" | "dark";
  className?: string;
  crestSize?: number;
}

export function FamilionBrandLockup({
  tone = "light",
  className,
  crestSize = 38,
}: FamilionWordmarkProps) {
  return (
    <span className={cn("inline-flex items-center gap-2.5 select-none", className)}>
      <span
        className={cn(
          "inline-flex items-center justify-center rounded-xl border-2 p-1 transition-transform duration-200 group-hover:rotate-[-4deg]",
          tone === "light"
            ? "border-editorial-ink bg-editorial-plum shadow-[0_2px_0_0_var(--editorial-ink)]"
            : "border-editorial-violet bg-editorial-plum shadow-[0_2px_0_0_var(--editorial-gold)]"
        )}
      >
        <LionCrestMark size={crestSize - 8} />
      </span>
      <span
        className={cn(
          "font-display-condensed text-2xl tracking-tight sm:text-[1.65rem]",
          tone === "light" ? "text-editorial-ink" : "text-editorial-paper"
        )}
      >
        FAMI
        <span
          className={
            tone === "light" ? "text-editorial-plum" : "text-editorial-gold"
          }
        >
          LION
        </span>
      </span>
    </span>
  );
}
