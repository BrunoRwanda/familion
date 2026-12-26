"use client";

import { Toaster as Sonner, type ToasterProps } from "sonner";

function Toaster({ ...props }: ToasterProps) {
  return (
    <Sonner
      position="bottom-right"
      toastOptions={{
        classNames: {
          toast:
            "group rounded-xl border border-border bg-card text-card-foreground shadow-xl font-sans",
          title: "text-xs font-bold text-foreground",
          description: "text-xs text-muted-foreground",
          actionButton:
            "bg-primary text-primary-foreground rounded-md text-xs font-semibold",
          cancelButton:
            "bg-muted text-muted-foreground rounded-md text-xs font-semibold",
        },
      }}
      {...props}
    />
  );
}

export { Toaster };
