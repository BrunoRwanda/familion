import * as React from "react";
import { cn } from "cn";

interface HeroVaultLionIllustrationProps {
  className?: string;
}

/**
 * Centerpiece cartoon / 3D-clay Royal Purple & Sunflower Gold Lion Mascot
 * proudly guarding an overflowing purple vault chest bursting with bright gold coins,
 * floating budget progress bars, and verified receipt seals.
 */
export function HeroVaultLionIllustration({
  className,
}: HeroVaultLionIllustrationProps) {
  return (
    <svg
      viewBox="0 0 820 500"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("h-auto w-full select-none", className)}
      role="img"
      aria-label="Familion Royal Purple and Sunflower Gold Lion Mascot guarding an overflowing household vault chest"
    >
      {/* Ground Neo-Brutalist Stage Shadow */}
      <ellipse
        cx="410"
        cy="458"
        rx="288"
        ry="24"
        fill="var(--editorial-ink)"
        opacity="0.13"
      />

      {/* Radiant Gold Aura Behind Lion & Vault */}
      <circle
        cx="410"
        cy="238"
        r="196"
        fill="var(--editorial-gold)"
        opacity="0.2"
      />
      <circle
        cx="410"
        cy="238"
        r="146"
        fill="var(--editorial-violet)"
        opacity="0.14"
      />

      {/* Comic Starburst Rays */}
      <g stroke="var(--editorial-gold)" strokeWidth="5" strokeLinecap="round">
        <line x1="200" y1="98" x2="174" y2="78" />
        <line x1="620" y1="96" x2="648" y2="76" />
        <line x1="158" y1="186" x2="126" y2="180" />
        <line x1="664" y1="182" x2="696" y2="176" />
      </g>

      {/* ==================== LION TAIL CURLING ON RIGHT ==================== */}
      <path
        d="M558 318C618 318 634 252 598 220C574 198 594 166 626 174"
        stroke="var(--editorial-ink)"
        strokeWidth="18"
        strokeLinecap="round"
      />
      <path
        d="M558 318C618 318 634 252 598 220C574 198 594 166 626 174"
        stroke="var(--editorial-gold)"
        strokeWidth="10"
        strokeLinecap="round"
      />
      {/* Tail Tuft */}
      <path
        d="M622 154C642 148 656 164 646 184C638 198 614 192 612 174C610 162 614 156 622 154Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="5"
      />

      {/* ==================== ROYAL LION TORSO & SHOULDERS ==================== */}
      <path
        d="M312 246C312 204 352 184 410 184C468 184 508 204 508 246L524 316H296L312 246Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="6"
        strokeLinejoin="round"
      />
      {/* Cape / Collar V-Trim */}
      <path
        d="M352 216L410 264L468 216"
        stroke="var(--editorial-gold)"
        strokeWidth="6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      {/* Gold Medallion on Lion's Chest */}
      <circle
        cx="410"
        cy="264"
        r="16"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4.5"
      />
      <path
        d="M405 269V259H416M405 264H413"
        stroke="var(--editorial-ink)"
        strokeWidth="3.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />

      {/* ==================== LION HEAD & CROWN MANE ==================== */}
      {/* Neo-brutalist drop shadow behind mane */}
      <path
        d="M410 40L434 54L462 45L476 70C498 73 512 90 509 113L527 141L506 150L521 180L500 192L503 222L479 225L465 254L445 244C434 257 421 266 410 272C399 266 386 257 375 244L355 254L341 225L317 222L320 192L299 180L314 150L293 141L311 113C308 90 322 73 344 70L358 45L386 54L410 40Z"
        transform="translate(0 7)"
        fill="var(--editorial-ink)"
      />
      {/* Golden Mane */}
      <path
        d="M410 40L434 54L462 45L476 70C498 73 512 90 509 113L527 141L506 150L521 180L500 192L503 222L479 225L465 254L445 244C434 257 421 266 410 272C399 266 386 257 375 244L355 254L341 225L317 222L320 192L299 180L314 150L293 141L311 113C308 90 322 73 344 70L358 45L386 54L410 40Z"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="6.5"
        strokeLinejoin="round"
      />
      {/* 3D Clay Highlight Arc on Mane */}
      <path
        d="M354 78C384 62 436 62 466 78"
        stroke="var(--editorial-paper)"
        strokeWidth="5"
        strokeLinecap="round"
        opacity="0.65"
      />
      {/* Inner Ears */}
      <path
        d="M327 104C321 86 335 72 353 81L359 93C344 97 335 105 332 116L327 104Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="4"
        strokeLinejoin="round"
      />
      <path
        d="M493 104C499 86 485 72 467 81L461 93C476 97 485 105 488 116L493 104Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="4"
        strokeLinejoin="round"
      />
      {/* Cheek Warmth Shading */}
      <ellipse
        cx="358"
        cy="168"
        rx="14"
        ry="9"
        fill="var(--editorial-mustard)"
        opacity="0.45"
      />
      <ellipse
        cx="462"
        cy="168"
        rx="14"
        ry="9"
        fill="var(--editorial-mustard)"
        opacity="0.45"
      />
      {/* Brow & Nose Bridge */}
      <path
        d="M356 126C372 121 388 126 392 140L389 168L410 183L431 168L428 140C432 126 448 121 464 126"
        stroke="var(--editorial-plum)"
        strokeWidth="9"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      {/* Nose */}
      <path
        d="M391 167H429L410 187L391 167Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="3.5"
        strokeLinejoin="round"
      />
      {/* Eyes + Specular Sparkle */}
      <circle cx="370" cy="147" r="8.5" fill="var(--editorial-ink)" />
      <circle cx="367.5" cy="144.5" r="2.8" fill="var(--editorial-paper)" />
      <circle cx="450" cy="147" r="8.5" fill="var(--editorial-ink)" />
      <circle cx="447.5" cy="144.5" r="2.8" fill="var(--editorial-paper)" />
      {/* Confident Smile */}
      <path
        d="M410 185V201M384 198C391 209 403 209 410 201C417 209 429 209 436 198"
        stroke="var(--editorial-ink)"
        strokeWidth="7"
        strokeLinecap="round"
        strokeLinejoin="round"
      />

      {/* ==================== OVERFLOWING PURPLE VAULT CHEST ==================== */}
      {/* Open Vault Back Lid (Muted Violet + Gold Trim) */}
      <rect
        x="246"
        y="272"
        width="328"
        height="48"
        rx="16"
        fill="var(--editorial-violet)"
        stroke="var(--editorial-ink)"
        strokeWidth="6"
      />

      {/* Mound of Bursting Gold Coins Inside Chest */}
      <g>
        <circle
          cx="296"
          cy="302"
          r="24"
          fill="var(--editorial-mustard)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        <circle
          cx="340"
          cy="292"
          r="27"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        <circle
          cx="388"
          cy="288"
          r="29"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        <circle
          cx="438"
          cy="290"
          r="28"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        <circle
          cx="484"
          cy="296"
          r="26"
          fill="var(--editorial-mustard)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        <circle
          cx="524"
          cy="306"
          r="22"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        {/* Coin Inner Rings */}
        <circle
          cx="340"
          cy="292"
          r="16"
          stroke="var(--editorial-mustard)"
          strokeWidth="3"
        />
        <circle
          cx="388"
          cy="288"
          r="17"
          stroke="var(--editorial-mustard)"
          strokeWidth="3"
        />
        <circle
          cx="438"
          cy="290"
          r="16"
          stroke="var(--editorial-mustard)"
          strokeWidth="3"
        />
      </g>

      {/* Vault Chest Main Body Shadow */}
      <rect
        x="234"
        y="320"
        width="352"
        height="136"
        rx="26"
        fill="var(--editorial-ink)"
      />
      {/* Vault Chest Main Body (Deep Royal Plum) */}
      <rect
        x="234"
        y="310"
        width="352"
        height="136"
        rx="26"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="6.5"
      />
      {/* Vault Inner Panel (Dark Aubergine) */}
      <rect
        x="254"
        y="330"
        width="312"
        height="96"
        rx="16"
        fill="var(--editorial-aubergine)"
        stroke="var(--editorial-violet)"
        strokeWidth="3.5"
      />
      {/* Vertical Gold Reinforcement Straps */}
      <rect
        x="290"
        y="310"
        width="24"
        height="136"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="5"
      />
      <rect
        x="506"
        y="310"
        width="24"
        height="136"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="5"
      />
      {/* Central Sunflower Gold Vault Dial Lock */}
      <circle
        cx="410"
        cy="378"
        r="34"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="6"
      />
      <circle
        cx="410"
        cy="378"
        r="21"
        fill="var(--editorial-aubergine)"
        stroke="var(--editorial-ink)"
        strokeWidth="4.5"
      />
      {/* Vault Dial Spokes */}
      <path
        d="M410 364V392M396 378H424"
        stroke="var(--editorial-gold)"
        strokeWidth="4.5"
        strokeLinecap="round"
      />
      <circle cx="410" cy="378" r="5" fill="var(--editorial-gold)" />

      {/* ==================== LION PAWS GUARDING CHEST RIM ==================== */}
      {/* Left Paw */}
      <g>
        <rect
          x="266"
          y="286"
          width="68"
          height="46"
          rx="22"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="6"
        />
        <line
          x1="289"
          y1="306"
          x2="289"
          y2="328"
          stroke="var(--editorial-ink)"
          strokeWidth="4.5"
          strokeLinecap="round"
        />
        <line
          x1="311"
          y1="306"
          x2="311"
          y2="328"
          stroke="var(--editorial-ink)"
          strokeWidth="4.5"
          strokeLinecap="round"
        />
      </g>
      {/* Right Paw */}
      <g>
        <rect
          x="486"
          y="286"
          width="68"
          height="46"
          rx="22"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="6"
        />
        <line
          x1="509"
          y1="306"
          x2="509"
          y2="328"
          stroke="var(--editorial-ink)"
          strokeWidth="4.5"
          strokeLinecap="round"
        />
        <line
          x1="531"
          y1="306"
          x2="531"
          y2="328"
          stroke="var(--editorial-ink)"
          strokeWidth="4.5"
          strokeLinecap="round"
        />
      </g>

      {/* ==================== FLOATING COINS AROUND VAULT ==================== */}
      <g transform="rotate(-14 176 266)">
        <circle
          cx="176"
          cy="266"
          r="26"
          fill="var(--editorial-ink)"
          transform="translate(0 5)"
        />
        <circle
          cx="176"
          cy="266"
          r="26"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5.5"
        />
        <circle
          cx="176"
          cy="266"
          r="15"
          stroke="var(--editorial-mustard)"
          strokeWidth="3"
        />
      </g>

      <g transform="rotate(16 648 274)">
        <circle
          cx="648"
          cy="274"
          r="24"
          fill="var(--editorial-ink)"
          transform="translate(0 5)"
        />
        <circle
          cx="648"
          cy="274"
          r="24"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5.5"
        />
        <circle
          cx="648"
          cy="274"
          r="14"
          stroke="var(--editorial-mustard)"
          strokeWidth="3"
        />
      </g>

      {/* Grounded Loose Coins */}
      <ellipse
        cx="210"
        cy="438"
        rx="24"
        ry="11"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4.5"
      />
      <ellipse
        cx="616"
        cy="438"
        rx="26"
        ry="11"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4.5"
      />

      {/* ==================== FLOATING UI BADGE LEFT: BUDGET PROGRESS ==================== */}
      <g transform="rotate(-4 128 156)">
        <rect
          x="36"
          y="124"
          width="196"
          height="78"
          rx="18"
          fill="var(--editorial-ink)"
        />
        <rect
          x="36"
          y="117"
          width="196"
          height="78"
          rx="18"
          fill="var(--editorial-aubergine)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        {/* Header Dots & Mini Bar */}
        <circle cx="62" cy="141" r="7" fill="var(--editorial-gold)" />
        <rect
          x="78"
          y="136"
          width="96"
          height="10"
          rx="5"
          fill="var(--editorial-paper)"
          opacity="0.9"
        />
        {/* Track & 84% Gold Fill */}
        <rect
          x="56"
          y="162"
          width="156"
          height="14"
          rx="7"
          fill="var(--editorial-plum)"
        />
        <rect
          x="56"
          y="162"
          width="130"
          height="14"
          rx="7"
          fill="var(--editorial-gold)"
        />
      </g>

      {/* ==================== FLOATING UI BADGE RIGHT: GLOWING RECEIPT SEAL ==================== */}
      <g transform="rotate(4 688 148)">
        <rect
          x="592"
          y="114"
          width="192"
          height="82"
          rx="18"
          fill="var(--editorial-ink)"
        />
        <rect
          x="592"
          y="107"
          width="192"
          height="82"
          rx="18"
          fill="var(--editorial-plum)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        {/* Emerald Confirmed Seal */}
        <circle
          cx="628"
          cy="148"
          r="19"
          fill="var(--editorial-emerald)"
          stroke="var(--editorial-ink)"
          strokeWidth="4"
        />
        <path
          d="M620 148L625.5 153.5L636.5 142.5"
          stroke="var(--editorial-ink)"
          strokeWidth="4.2"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
        {/* Receipt Lines */}
        <rect
          x="658"
          y="133"
          width="102"
          height="11"
          rx="5.5"
          fill="var(--editorial-paper)"
        />
        <rect
          x="658"
          y="153"
          width="74"
          height="10"
          rx="5"
          fill="var(--editorial-gold)"
        />
      </g>
    </svg>
  );
}
