import * as React from "react"
import { cn } from "cn"

function Textarea({ className, ...props }: React.ComponentProps<"textarea">) {
  return (
    <textarea
      data-slot="textarea"
      className={cn(
        "flex field-sizing-content min-h-20 w-full rounded-xl border border-input bg-background/70 px-3 py-2.5 text-sm text-foreground shadow-2xs transition-all duration-150 outline-none placeholder:text-muted-foreground/80 hover:border-primary-hover/45 focus-visible:border-primary-hover focus-visible:bg-card focus-visible:ring-3 focus-visible:ring-ring/25 disabled:cursor-not-allowed disabled:bg-muted/60 disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:bg-background/55 dark:focus-visible:border-secondary/75 dark:focus-visible:bg-background/85 dark:focus-visible:ring-secondary/20 dark:aria-invalid:border-destructive/60 dark:aria-invalid:ring-destructive/35",
        className
      )}
      {...props}
    />
  )
}

export { Textarea }
