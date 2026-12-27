"use client";

import * as React from "react";
import { cn } from "cn";

interface RevealProps extends React.ComponentProps<"div"> {
  delayMs?: number;
}

/**
 * Lightweight section wrapper that keeps content 100% visible for instant
 * scrolling and full-page captures, while preserving smooth layout transitions.
 */
export function Reveal({
  children,
  className,
  delayMs,
  style,
  ...props
}: RevealProps) {
  return (
    <div
      style={delayMs ? { transitionDelay: `${delayMs}ms`, ...style } : style}
      className={cn("opacity-100 transition-opacity duration-300", className)}
      {...props}
    >
      {children}
    </div>
  );
}
