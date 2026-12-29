import type { Metadata, Viewport } from "next";
import "./app.css";

export const metadata: Metadata = {
  title: "Familion App — Family & Personal Finance Ledger",
  description:
    "Run the full Familion GPUI application directly in your browser via WebAssembly.",
};

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  maximumScale: 1,
  interactiveWidget: "resizes-content",
};

export default function AppHostLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return <>{children}</>;
}
