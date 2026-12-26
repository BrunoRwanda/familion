"use client"

import * as React from "react"
import {
  Radio,
  RadioGroup as RadioGroupPrimitive,
  RadioIndicator,
} from "@ui-sdk/react/radio"
import { cn } from "cn"

function RadioGroup({
  className,
  ...props
}: React.ComponentProps<typeof RadioGroupPrimitive>) {
  return (
    <RadioGroupPrimitive
      className={cn("grid w-full gap-2", className)}
      {...props}
    />
  )
}

function RadioGroupItem({
  className,
  ...props
}: React.ComponentProps<typeof Radio>) {
  return (
    <Radio
      className={cn(
        "group/radio-group-item peer relative flex aspect-square size-4.5 shrink-0 cursor-pointer items-center justify-center rounded-full border border-input bg-background/70 shadow-2xs transition-all duration-150 outline-none hover:border-primary-hover/60 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/45 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:bg-background/55 data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground dark:data-checked:border-primary-hover dark:data-checked:bg-primary",
        className
      )}
      {...props}
    >
      <RadioIndicator className="flex size-full items-center justify-center data-unchecked:invisible">
        <span className="size-2 rounded-full bg-primary-foreground shadow-2xs" />
      </RadioIndicator>
    </Radio>
  )
}

export { RadioGroup, RadioGroupItem }
