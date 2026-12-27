import * as React from "react";
import { cn } from "cn";

/**
 * Chunky cartoon golden Lion Paw gripping the edge of a UI card or headline.
 */
export function PeekingLionPaw({ className }: { className?: string }) {
  return (
    <svg
      width="68"
      height="54"
      viewBox="0 0 68 54"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("pointer-events-none select-none", className)}
      aria-hidden="true"
    >
      {/* Offset Ink Shadow */}
      <rect
        x="6"
        y="12"
        width="56"
        height="38"
        rx="19"
        fill="var(--editorial-ink)"
      />
      {/* Golden Fur Paw */}
      <rect
        x="6"
        y="7"
        width="56"
        height="38"
        rx="19"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4.5"
      />
      {/* Highlight */}
      <path
        d="M19 16H49"
        stroke="var(--editorial-paper)"
        strokeWidth="3"
        strokeLinecap="round"
        opacity="0.65"
      />
      {/* Royal Plum Toe Pads */}
      <circle cx="21" cy="28" r="4.2" fill="var(--editorial-plum)" />
      <circle cx="34" cy="25" r="4.8" fill="var(--editorial-plum)" />
      <circle cx="47" cy="28" r="4.2" fill="var(--editorial-plum)" />
      {/* Grip Divisions */}
      <line
        x1="26"
        y1="34"
        x2="26"
        y2="44"
        stroke="var(--editorial-ink)"
        strokeWidth="3.5"
        strokeLinecap="round"
      />
      <line
        x1="42"
        y1="34"
        x2="42"
        y2="44"
        stroke="var(--editorial-ink)"
        strokeWidth="3.5"
        strokeLinecap="round"
      />
    </svg>
  );
}

/**
 * Curious peeking Lion mascot head & paws popping over the top edge of a showcase card.
 */
export function PeekingCuriousLion({ className }: { className?: string }) {
  return (
    <svg
      width="116"
      height="72"
      viewBox="0 0 116 72"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("pointer-events-none select-none", className)}
      aria-hidden="true"
    >
      {/* Top Mane Crown */}
      <path
        d="M58 6L70 13L85 9L92 22C102 24 108 34 105 46L108 62H8L11 46C8 34 14 24 24 22L31 9L46 13L58 6Z"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4.8"
        strokeLinejoin="round"
      />
      {/* Ears */}
      <circle
        cx="26"
        cy="30"
        r="7"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="3.5"
      />
      <circle
        cx="90"
        cy="30"
        r="7"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="3.5"
      />
      {/* Curious Eyes Peeking Over Edge */}
      <path
        d="M35 39C42 36 49 38 51 44M81 39C74 36 67 38 65 44"
        stroke="var(--editorial-plum)"
        strokeWidth="4.5"
        strokeLinecap="round"
      />
      <circle cx="42" cy="48" r="5" fill="var(--editorial-ink)" />
      <circle cx="40.5" cy="46.5" r="1.8" fill="var(--editorial-paper)" />
      <circle cx="74" cy="48" r="5" fill="var(--editorial-ink)" />
      <circle cx="72.5" cy="46.5" r="1.8" fill="var(--editorial-paper)" />
      {/* Little Nose */}
      <path
        d="M52 54H64L58 61L52 54Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="3"
        strokeLinejoin="round"
      />
      {/* Two Tiny Paws Resting on Card Rim */}
      <rect
        x="12"
        y="53"
        width="24"
        height="15"
        rx="7.5"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4"
      />
      <rect
        x="80"
        y="53"
        width="24"
        height="15"
        rx="7.5"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4"
      />
    </svg>
  );
}

/**
 * Cute mini Royal Purple & Sunflower Gold Lion mascot sitting in the bottom-left
 * corner of the Pure Obsidian footer beside a verified family coin.
 */
export function FooterMiniLion({ className }: { className?: string }) {
  return (
    <svg
      width="136"
      height="112"
      viewBox="0 0 136 112"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("select-none", className)}
      role="img"
      aria-label="Mini Familion Lion mascot"
    >
      {/* Tail Curl */}
      <path
        d="M84 88C108 88 114 66 100 55"
        stroke="var(--editorial-gold)"
        strokeWidth="6"
        strokeLinecap="round"
      />
      <circle
        cx="100"
        cy="51"
        r="7"
        fill="var(--editorial-violet)"
        stroke="var(--editorial-gold)"
        strokeWidth="3"
      />
      {/* Sitting Royal Plum Sweater Body */}
      <path
        d="M36 62C36 52 46 46 58 46C70 46 80 52 80 62L86 98H30L36 62Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-violet)"
        strokeWidth="4"
        strokeLinejoin="round"
      />
      {/* Sitting Front Golden Paws */}
      <rect
        x="34"
        y="88"
        width="20"
        height="14"
        rx="7"
        fill="var(--editorial-gold)"
      />
      <rect
        x="62"
        y="88"
        width="20"
        height="14"
        rx="7"
        fill="var(--editorial-gold)"
      />
      {/* Lion Mane Head */}
      <path
        d="M58 10L66 15L75 12L80 20C86 21 91 27 90 34L95 43L89 46L93 55L86 59L82 67L58 72L34 67L30 59L23 55L27 46L21 43L26 34C25 27 30 21 36 20L41 12L50 15L58 10Z"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-plum)"
        strokeWidth="4.5"
        strokeLinejoin="round"
      />
      {/* Face Details */}
      <circle cx="47" cy="41" r="3.4" fill="var(--editorial-ink)" />
      <circle cx="69" cy="41" r="3.4" fill="var(--editorial-ink)" />
      <path d="M53 47H63L58 53L53 47Z" fill="var(--editorial-plum)" />
      <path
        d="M50 56C53 59 56 59 58 56C60 59 63 59 66 56"
        stroke="var(--editorial-plum)"
        strokeWidth="3.5"
        strokeLinecap="round"
      />
      {/* Stacked Mini Gold Coin Beside Lion */}
      <circle
        cx="112"
        cy="88"
        r="14"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-plum)"
        strokeWidth="4"
      />
      <circle
        cx="112"
        cy="88"
        r="7.5"
        stroke="var(--editorial-mustard)"
        strokeWidth="2.5"
      />
    </svg>
  );
}
