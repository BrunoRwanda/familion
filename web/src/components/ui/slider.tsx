import * as React from "react"
import {
  SliderControl,
  SliderIndicator,
  Slider as SliderRoot,
  SliderThumb,
  SliderTrack,
} from "@ui-sdk/react/slider"
import { cn } from "cn"

function Slider({
  className,
  defaultValue,
  value,
  min = 0,
  max = 100,
  ...props
}: React.ComponentProps<typeof SliderRoot>) {
  const _values = Array.isArray(value)
    ? value
    : Array.isArray(defaultValue)
      ? defaultValue
      : [min, max]

  return (
    <SliderRoot
      className={cn("w-full data-horizontal:w-full data-vertical:h-full", className)}
      defaultValue={defaultValue}
      value={value}
      min={min}
      max={max}
      thumbAlignment="edge"
      {...props}
    >
      <SliderControl className="relative flex h-5 w-full touch-none items-center select-none data-disabled:opacity-50 data-vertical:h-full data-vertical:min-h-40 data-vertical:w-auto data-vertical:flex-col">
        <SliderTrack className="relative h-2 w-full grow overflow-hidden rounded-full bg-muted shadow-[inset_0_1px_2px_rgba(0,0,0,0.2)] select-none data-vertical:h-full data-vertical:w-2">
          <SliderIndicator className="h-full rounded-full bg-gradient-to-r from-primary to-primary-hover select-none data-vertical:w-full" />
        </SliderTrack>
        {Array.from({ length: _values.length }, (_, index) => (
          <SliderThumb
            key={index}
            index={index}
            className="relative block size-4.5 shrink-0 cursor-grab rounded-full border-2 border-primary bg-white shadow-md ring-primary/30 transition-[transform,box-shadow] duration-150 select-none after:absolute after:-inset-2 hover:scale-105 hover:ring-4 focus-visible:ring-4 focus-visible:outline-hidden active:cursor-grabbing active:scale-95 active:ring-4 disabled:pointer-events-none disabled:opacity-50 dark:border-secondary dark:ring-secondary/30"
          />
        ))}
      </SliderControl>
    </SliderRoot>
  )
}

export { Slider }
