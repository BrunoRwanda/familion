import * as React from "react"
import {
  AccordionHeader as AccordionHeaderPrimitive,
  AccordionItem as AccordionItemPrimitive,
  AccordionPanel as AccordionPanelPrimitive,
  Accordion as AccordionPrimitive,
  AccordionTrigger as AccordionTriggerPrimitive,
} from "@ui-sdk/react/accordion"
import { cn } from "cn"
import { ChevronDownIcon } from "lucide-react"

function Accordion({
  className,
  collapsible = true,
  ...props
}: React.ComponentProps<typeof AccordionPrimitive>) {
  return (
    <AccordionPrimitive
      collapsible={collapsible}
      className={cn("flex w-full flex-col divide-y divide-border/75", className)}
      {...props}
    />
  )
}

function AccordionItem({
  className,
  ...props
}: React.ComponentProps<typeof AccordionItemPrimitive>) {
  return (
    <AccordionItemPrimitive
      className={cn("transition-colors", className)}
      {...props}
    />
  )
}

function AccordionTrigger({
  className,
  children,
  ...props
}: Omit<React.ComponentProps<typeof AccordionTriggerPrimitive>, "children"> & {
  children?: React.ReactNode
}) {
  return (
    <AccordionHeaderPrimitive className="flex">
      <AccordionTriggerPrimitive
        className={cn(
          "group/accordion-trigger relative flex flex-1 cursor-pointer items-center justify-between gap-3 rounded-lg py-3 text-left text-xs font-bold tracking-[-0.005em] text-foreground transition-colors outline-none hover:text-primary-hover focus-visible:ring-2 focus-visible:ring-ring/45 aria-disabled:pointer-events-none aria-disabled:opacity-50 dark:hover:text-secondary",
          className
        )}
        {...props}
      >
        <span>{children}</span>
        <ChevronDownIcon
          data-slot="accordion-trigger-icon"
          className="pointer-events-none size-4 shrink-0 text-muted-foreground transition-transform duration-200 group-aria-expanded/accordion-trigger:rotate-180 group-aria-expanded/accordion-trigger:text-primary-hover dark:group-aria-expanded/accordion-trigger:text-secondary"
        />
      </AccordionTriggerPrimitive>
    </AccordionHeaderPrimitive>
  )
}

function AccordionContent({
  className,
  children,
  ...props
}: Omit<React.ComponentProps<typeof AccordionPanelPrimitive>, "children"> & {
  children?: React.ReactNode
}) {
  return (
    <AccordionPanelPrimitive
      className="overflow-hidden text-xs leading-relaxed text-muted-foreground data-open:animate-accordion-down data-closed:animate-accordion-up"
      {...props}
    >
      <div
        className={cn(
          "pt-0 pb-3.5 [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground [&_p:not(:last-child)]:mb-3",
          className
        )}
      >
        {children}
      </div>
    </AccordionPanelPrimitive>
  )
}

export { Accordion, AccordionItem, AccordionTrigger, AccordionContent }
