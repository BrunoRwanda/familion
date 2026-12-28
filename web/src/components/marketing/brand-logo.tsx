import * as React from "react";
import { cn } from "cn";

interface LionCrestMarkProps {
  className?: string;
  size?: number;
}

/**
 * Familion brand emblem backed by the updated `/branding/icon.png` asset.
 */
export function LionCrestMark({ className, size = 38 }: LionCrestMarkProps) {
  return (
    <img
      src="/branding/icon.png"
      alt="Familion"
      width={size}
      height={size}
      style={{ width: size, height: size }}
      className={cn("shrink-0 object-contain", className)}
    />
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
      <span className="inline-flex items-center justify-center transition-transform duration-200 group-hover:rotate-[-4deg]">
        <LionCrestMark size={crestSize} />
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
