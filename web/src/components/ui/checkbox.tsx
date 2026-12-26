"use client"

import * as React from "react"
import {
  CheckboxIndicator,
  Checkbox as CheckboxPrimitive,
} from "@ui-sdk/react/checkbox"
import { cn } from "cn"
import { CheckIcon } from "lucide-react"

function Checkbox({
  className,
  ...props
}: React.ComponentProps<typeof CheckboxPrimitive>) {
  return (
    <CheckboxPrimitive
      className={cn(
        "peer relative flex size-4.5 shrink-0 cursor-pointer items-center justify-center rounded-[6px] border border-input bg-background/70 shadow-2xs transition-all duration-150 outline-none hover:border-primary-hover/60 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/45 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:bg-background/55 data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground data-checked:shadow-[inset_0_1px_0_0_rgba(255,255,255,0.2)] dark:data-checked:border-primary-hover dark:data-checked:bg-primary",
        className
      )}
      {...props}
    >
      <CheckboxIndicator className="grid place-content-center text-current transition-none data-unchecked:invisible [&>svg]:size-3.5 [&>svg]:stroke-[2.75]">
        <CheckIcon />
      </CheckboxIndicator>
    </CheckboxPrimitive>
  )
}

export { Checkbox }
