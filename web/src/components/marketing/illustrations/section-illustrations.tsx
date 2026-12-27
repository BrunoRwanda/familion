import * as React from "react";
import { cn } from "cn";

/**
 * Manifesto Left Flank: Friendly stylized Lion Crest badge with Ledger Star.
 */
export function ManifestoLionIllustration({
  className,
}: {
  className?: string;
}) {
  return (
    <svg
      viewBox="0 0 180 180"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("h-auto w-full select-none", className)}
      aria-hidden="true"
    >
      {/* Tilted Plum Card Backing */}
      <g transform="rotate(-7 90 90)">
        <rect
          x="24"
          y="30"
          width="132"
          height="126"
          rx="28"
          fill="var(--editorial-ink)"
        />
        <rect
          x="24"
          y="22"
          width="132"
          height="126"
          rx="28"
          fill="var(--editorial-plum)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        {/* Lion Crest Inside */}
        <path
          d="M90 38L100 44L112 40L118 51C126 52 132 59 131 68L138 79L130 83L135 95L127 100L128 112L118 113L112 124L104 120C99 125 94 129 90 131C86 129 81 125 76 120L68 124L62 113L52 112L53 100L45 95L50 83L42 79L49 68C48 59 54 52 62 51L68 40L80 44L90 38Z"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="4.5"
          strokeLinejoin="round"
        />
        <circle cx="76" cy="81" r="4.5" fill="var(--editorial-ink)" />
        <circle cx="104" cy="81" r="4.5" fill="var(--editorial-ink)" />
        <path d="M83 89H97L90 97L83 89Z" fill="var(--editorial-plum)" />
        <path
          d="M79 101C83 106 88 105 90 101C92 105 97 106 101 101"
          stroke="var(--editorial-ink)"
          strokeWidth="4"
          strokeLinecap="round"
        />
      </g>
    </svg>
  );
}

/**
 * Manifesto Right Flank: Floating 3D-clay Sunflower Gold & Royal Violet Family Vault.
 */
export function ManifestoVaultIllustration({
  className,
}: {
  className?: string;
}) {
  return (
    <svg
      viewBox="0 0 180 180"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("h-auto w-full select-none", className)}
      aria-hidden="true"
    >
      <g transform="rotate(6 90 90)">
        <rect
          x="26"
          y="32"
          width="128"
          height="122"
          rx="28"
          fill="var(--editorial-ink)"
        />
        <rect
          x="26"
          y="24"
          width="128"
          height="122"
          rx="28"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        <rect
          x="42"
          y="40"
          width="96"
          height="90"
          rx="18"
          fill="var(--editorial-aubergine)"
          stroke="var(--editorial-ink)"
          strokeWidth="4.5"
        />
        {/* Vault Wheel */}
        <circle
          cx="90"
          cy="85"
          r="25"
          fill="var(--editorial-plum)"
          stroke="var(--editorial-gold)"
          strokeWidth="5"
        />
        <path
          d="M90 69V101M74 85H106M79 74L101 96M101 74L79 96"
          stroke="var(--editorial-gold)"
          strokeWidth="4"
          strokeLinecap="round"
        />
        <circle
          cx="90"
          cy="85"
          r="7"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="3"
        />
      </g>
    </svg>
  );
}

/**
 * Small flanking coin-bolt & handover token illustrations for the Ecosystem headline.
 */
export function EcosystemTokenIllustration({
  variant,
  className,
}: {
  variant: "left" | "right";
  className?: string;
}) {
  if (variant === "left") {
    return (
      <svg
        viewBox="0 0 96 96"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
        className={cn("h-16 w-16 select-none sm:h-20 sm:w-20", className)}
        aria-hidden="true"
      >
        <circle
          cx="48"
          cy="52"
          r="34"
          fill="var(--editorial-ink)"
        />
        <circle
          cx="48"
          cy="46"
          r="34"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
        />
        <circle
          cx="48"
          cy="46"
          r="22"
          stroke="var(--editorial-mustard)"
          strokeWidth="3.5"
        />
        <path
          d="M51 30L37 48H48L45 62L59 44H48L51 30Z"
          fill="var(--editorial-plum)"
          stroke="var(--editorial-ink)"
          strokeWidth="3"
          strokeLinejoin="round"
        />
      </svg>
    );
  }

  return (
    <svg
      viewBox="0 0 96 96"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("h-16 w-16 select-none sm:h-20 sm:w-20", className)}
      aria-hidden="true"
    >
      <rect
        x="14"
        y="22"
        width="68"
        height="58"
        rx="18"
        fill="var(--editorial-ink)"
      />
      <rect
        x="14"
        y="16"
        width="68"
        height="58"
        rx="18"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="5"
      />
      <path
        d="M32 38H64M64 38L55 30M64 38L55 46"
        stroke="var(--editorial-gold)"
        strokeWidth="4.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M64 54H32M32 54L41 46M32 54L41 62"
        stroke="var(--editorial-paper)"
        strokeWidth="4.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/**
 * Quick Onboarding Right Column: Glowing purple vault box opening with radiant
 * Sunflower Gold light and a magnifying glass inspecting a verified gold coin.
 */
export function OnboardingVaultGlowIllustration({
  className,
}: {
  className?: string;
}) {
  return (
    <svg
      viewBox="0 0 460 400"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("h-auto w-full select-none", className)}
      role="img"
      aria-label="Glowing purple vault opening with radiant Sunflower Gold light and magnifying glass inspecting a verified gold coin"
    >
      {/* Ground Shadow */}
      <ellipse
        cx="230"
        cy="360"
        rx="168"
        ry="18"
        fill="var(--editorial-ink)"
        opacity="0.14"
      />

      {/* Radiant Sunflower Gold Light Beams Coning Out of Open Vault */}
      <path
        d="M148 214L72 56H388L312 214H148Z"
        fill="var(--editorial-gold)"
        opacity="0.28"
      />
      <path
        d="M174 214L130 46H330L286 214H174Z"
        fill="var(--editorial-gold)"
        opacity="0.42"
      />

      {/* Sparkle Stars in Light Beam */}
      <path
        d="M118 102L123 114L135 119L123 124L118 136L113 124L101 119L113 114L118 102Z"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="3"
        strokeLinejoin="round"
      />
      <path
        d="M348 86L352 96L362 100L352 104L348 114L344 104L334 100L344 96L348 86Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="3"
        strokeLinejoin="round"
      />

      {/* Open Tilted Vault Lid */}
      <g transform="rotate(-18 148 206)">
        <rect
          x="104"
          y="156"
          width="226"
          height="36"
          rx="14"
          fill="var(--editorial-violet)"
          stroke="var(--editorial-ink)"
          strokeWidth="5.5"
        />
        <rect
          x="192"
          y="146"
          width="50"
          height="14"
          rx="7"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="4"
        />
      </g>

      {/* Vault Box Shadow */}
      <rect
        x="108"
        y="222"
        width="244"
        height="132"
        rx="24"
        fill="var(--editorial-ink)"
      />
      {/* Vault Box Base (Deep Royal Plum) */}
      <rect
        x="108"
        y="212"
        width="244"
        height="132"
        rx="24"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="6"
      />
      {/* Glowing Gold Rim Inside Open Box */}
      <rect
        x="126"
        y="212"
        width="208"
        height="18"
        rx="9"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4.5"
      />
      {/* Dark Aubergine Front Recessed Panel */}
      <rect
        x="132"
        y="246"
        width="196"
        height="76"
        rx="14"
        fill="var(--editorial-aubergine)"
        stroke="var(--editorial-violet)"
        strokeWidth="3.5"
      />
      {/* Keyhole Escutcheon */}
      <circle
        cx="230"
        cy="284"
        r="20"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="4.5"
      />
      <circle cx="230" cy="280" r="5.5" fill="var(--editorial-ink)" />
      <path
        d="M227 283L225 294H235L233 283H227Z"
        fill="var(--editorial-ink)"
      />

      {/* ==================== FLOATING VERIFIED GOLD COIN ==================== */}
      <circle
        cx="248"
        cy="132"
        r="54"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="6"
      />
      <circle
        cx="248"
        cy="132"
        r="38"
        fill="var(--editorial-mustard)"
        opacity="0.35"
      />
      <circle
        cx="248"
        cy="132"
        r="38"
        stroke="var(--editorial-ink)"
        strokeWidth="4"
      />
      {/* Verified Check Seal Inside Coin */}
      <circle
        cx="248"
        cy="132"
        r="22"
        fill="var(--editorial-emerald)"
        stroke="var(--editorial-ink)"
        strokeWidth="4"
      />
      <path
        d="M238 132L245 139L259 125"
        stroke="var(--editorial-ink)"
        strokeWidth="5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />

      {/* ==================== MAGNIFYING GLASS INSPECTING COIN ==================== */}
      <g>
        {/* Handle */}
        <path
          d="M308 176L378 238"
          stroke="var(--editorial-ink)"
          strokeWidth="24"
          strokeLinecap="round"
        />
        <path
          d="M308 176L378 238"
          stroke="var(--editorial-aubergine)"
          strokeWidth="14"
          strokeLinecap="round"
        />
        {/* Handle Gold Ferrule */}
        <circle
          cx="314"
          cy="181"
          r="10"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="4"
        />
        {/* Lens Outer Ring */}
        <circle
          cx="256"
          cy="134"
          r="68"
          stroke="var(--editorial-ink)"
          strokeWidth="15"
        />
        <circle
          cx="256"
          cy="134"
          r="68"
          stroke="var(--editorial-violet)"
          strokeWidth="7"
        />
        {/* Lens Specular Glare */}
        <path
          d="M212 98C224 84 242 78 260 80"
          stroke="var(--editorial-paper)"
          strokeWidth="6"
          strokeLinecap="round"
          opacity="0.85"
        />
      </g>
    </svg>
  );
}

/**
 * Trust & Privacy Left Column: Playful Royal Purple & Sunflower Gold
 * Lion Crest Shield interlocked with a heavy 3D-clay Padlock.
 */
export function LionShieldPadlockIllustration({
  className,
}: {
  className?: string;
}) {
  return (
    <svg
      viewBox="0 0 460 400"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={cn("h-auto w-full select-none", className)}
      role="img"
      aria-label="Familion Royal Purple and Sunflower Gold Lion Shield and Padlock security illustration"
    >
      {/* Ground Shadow */}
      <ellipse
        cx="232"
        cy="366"
        rx="164"
        ry="18"
        fill="var(--editorial-ink)"
        opacity="0.13"
      />

      {/* Soft Aura */}
      <circle
        cx="214"
        cy="196"
        r="148"
        fill="var(--editorial-violet)"
        opacity="0.14"
      />

      {/* ==================== ROYAL PURPLE HERALDIC SHIELD ==================== */}
      {/* Shield Offset Ink Shadow */}
      <path
        d="M204 42L334 82V188C334 268 276 322 204 350C132 322 74 268 74 188V82L204 42Z"
        transform="translate(0 10)"
        fill="var(--editorial-ink)"
      />
      {/* Shield Gold Outer Frame */}
      <path
        d="M204 42L334 82V188C334 268 276 322 204 350C132 322 74 268 74 188V82L204 42Z"
        fill="var(--editorial-gold)"
        stroke="var(--editorial-ink)"
        strokeWidth="6.5"
        strokeLinejoin="round"
      />
      {/* Shield Deep Royal Plum Core */}
      <path
        d="M204 64L312 97V186C312 252 263 298 204 324C145 298 96 252 96 186V97L204 64Z"
        fill="var(--editorial-plum)"
        stroke="var(--editorial-ink)"
        strokeWidth="5"
        strokeLinejoin="round"
      />
      {/* Shield Left-Half Subtle Aubergine Facet for 3D Depth */}
      <path
        d="M204 68V320C148 295 100 250 100 186V99L204 68Z"
        fill="var(--editorial-aubergine)"
        opacity="0.45"
      />

      {/* Geometric Lion Crest Embossed on Shield */}
      <g transform="translate(132 104)">
        <path
          d="M72 8L86 16L101 11L108 25C119 27 127 36 125 48L134 63L124 68L131 84L120 90L122 107L109 109L102 125L91 119C85 126 78 131 72 134C66 131 59 126 53 119L42 125L35 109L22 107L24 90L13 84L20 68L10 63L19 48C17 36 25 27 36 25L43 11L58 16L72 8Z"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="5.5"
          strokeLinejoin="round"
        />
        <circle cx="53" cy="66" r="5.5" fill="var(--editorial-ink)" />
        <circle cx="91" cy="66" r="5.5" fill="var(--editorial-ink)" />
        <path d="M62 77H82L72 88L62 77Z" fill="var(--editorial-plum)" />
        <path
          d="M57 93C62 99 68 99 72 94C76 99 82 99 87 93"
          stroke="var(--editorial-ink)"
          strokeWidth="5"
          strokeLinecap="round"
        />
      </g>

      {/* ==================== INTERLOCKED 3D PADLOCK (BOTTOM RIGHT) ==================== */}
      <g transform="translate(254 192)">
        {/* Shackle */}
        <path
          d="M36 58V34C36 14 52 0 72 0C92 0 108 14 108 34V58"
          stroke="var(--editorial-ink)"
          strokeWidth="22"
          strokeLinecap="round"
        />
        <path
          d="M36 58V34C36 14 52 0 72 0C92 0 108 14 108 34V58"
          stroke="var(--editorial-paper)"
          strokeWidth="11"
          strokeLinecap="round"
        />
        {/* Padlock Body Shadow */}
        <rect
          x="12"
          y="58"
          width="120"
          height="100"
          rx="24"
          fill="var(--editorial-ink)"
        />
        {/* Padlock Sunflower Gold Body */}
        <rect
          x="12"
          y="50"
          width="120"
          height="100"
          rx="24"
          fill="var(--editorial-gold)"
          stroke="var(--editorial-ink)"
          strokeWidth="6"
        />
        {/* Padlock Rich Mustard Bottom Strip */}
        <path
          d="M15 122H129V128C129 139 120 147 109 147H35C24 147 15 139 15 128V122Z"
          fill="var(--editorial-mustard)"
        />
        {/* Keyhole */}
        <circle
          cx="72"
          cy="92"
          r="15"
          fill="var(--editorial-aubergine)"
          stroke="var(--editorial-ink)"
          strokeWidth="4"
        />
        <circle cx="72" cy="89" r="4.5" fill="var(--editorial-gold)" />
        <path
          d="M69.5 92L68 101H76L74.5 92H69.5Z"
          fill="var(--editorial-gold)"
        />
      </g>

      {/* Floating Verified Emerald Pill Top-Left */}
      <g transform="rotate(-8 88 94)">
        <rect
          x="26"
          y="74"
          width="116"
          height="42"
          rx="21"
          fill="var(--editorial-ink)"
        />
        <rect
          x="26"
          y="69"
          width="116"
          height="42"
          rx="21"
          fill="var(--editorial-aubergine)"
          stroke="var(--editorial-ink)"
          strokeWidth="4.5"
        />
        <circle cx="50" cy="90" r="10" fill="var(--editorial-emerald)" />
        <path
          d="M45.5 90L48.5 93L55 86.5"
          stroke="var(--editorial-ink)"
          strokeWidth="3"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
        <rect
          x="68"
          y="85"
          width="56"
          height="10"
          rx="5"
          fill="var(--editorial-paper)"
        />
      </g>
    </svg>
  );
}
