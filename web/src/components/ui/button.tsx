import * as React from "react"
import { Button as ButtonPrimitive } from "@ui-sdk/react/button"
import { cva, type VariantProps } from "class-variance-authority"
import { cn } from "cn"

const buttonVariants = cva(
  "group/button inline-flex shrink-0 cursor-pointer items-center justify-center rounded-xl border border-transparent bg-clip-padding text-sm font-semibold tracking-[-0.01em] whitespace-nowrap transition-all duration-150 outline-none select-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/45 active:not-aria-[haspopup]:scale-[0.985] disabled:pointer-events-none disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
  {
    variants: {
      variant: {
        default:
          "border-white/12 bg-primary text-primary-foreground shadow-[inset_0_1px_0_0_rgba(255,255,255,0.18),0_2px_6px_-1px_rgba(99,79,150,0.45)] hover:bg-primary-hover hover:shadow-[inset_0_1px_0_0_rgba(255,255,255,0.22),0_4px_12px_-2px_rgba(120,98,176,0.55)] active:bg-primary-pressed",
        gold:
          "border-white/35 bg-secondary font-bold text-secondary-foreground shadow-[inset_0_1px_0_0_rgba(255,255,255,0.5),0_2px_8px_-1px_rgba(255,198,7,0.35)] hover:brightness-105 hover:shadow-[inset_0_1px_0_0_rgba(255,255,255,0.6),0_4px_14px_-2px_rgba(255,198,7,0.45)] active:brightness-95",
        outline:
          "border-border bg-card/85 text-foreground shadow-2xs hover:border-primary-hover/55 hover:bg-primary/8 aria-expanded:border-primary-hover/60 aria-expanded:bg-primary/12 dark:border-input dark:bg-card/70 dark:hover:border-primary-hover/60 dark:hover:bg-primary-deep/55",
        secondary:
          "border-primary-hover/30 bg-primary-deep text-white shadow-[inset_0_1px_0_0_rgba(255,255,255,0.1),0_1px_3px_rgba(0,0,0,0.25)] hover:border-primary-hover/50 hover:bg-primary-pressed aria-expanded:bg-primary-pressed aria-expanded:text-white",
        ghost:
          "text-foreground/80 hover:bg-primary/12 hover:text-foreground aria-expanded:bg-primary/15 aria-expanded:text-foreground dark:hover:bg-primary-deep/55",
        destructive:
          "border-white/15 bg-destructive text-destructive-foreground shadow-[inset_0_1px_0_0_rgba(255,255,255,0.18),0_2px_6px_-1px_rgba(229,56,59,0.4)] hover:brightness-110 focus-visible:border-destructive/50 focus-visible:ring-destructive/30",
        link: "text-primary-hover underline-offset-4 hover:text-primary hover:underline dark:hover:text-secondary",
      },
      size: {
        default:
          "h-9 gap-2 px-3.5 has-data-[icon=inline-end]:pr-3 has-data-[icon=inline-start]:pl-3",
        xs: "h-7 gap-1 rounded-lg px-2.5 text-xs in-data-[slot=button-group]:rounded-xl has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2 [&_svg:not([class*='size-'])]:size-3.5",
        sm: "h-8 gap-1.5 rounded-[10px] px-3 text-xs in-data-[slot=button-group]:rounded-xl has-data-[icon=inline-end]:pr-2.5 has-data-[icon=inline-start]:pl-2.5 [&_svg:not([class*='size-'])]:size-3.5",
        lg: "h-10 gap-2 px-5 text-sm has-data-[icon=inline-end]:pr-4 has-data-[icon=inline-start]:pl-4",
        icon: "size-9",
        "icon-xs":
          "size-7 rounded-lg in-data-[slot=button-group]:rounded-xl [&_svg:not([class*='size-'])]:size-3.5",
        "icon-sm":
          "size-8 rounded-[10px] in-data-[slot=button-group]:rounded-xl",
        "icon-lg": "size-10",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  }
)

function Button({
  className,
  variant = "default",
  size = "default",
  ...props
}: React.ComponentProps<typeof ButtonPrimitive> &
  VariantProps<typeof buttonVariants>) {
  return (
    <ButtonPrimitive
      className={cn(buttonVariants({ variant, size, className }))}
      {...props}
    />
  )
}

export { Button, buttonVariants }
