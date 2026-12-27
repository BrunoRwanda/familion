import type { Metadata } from "next";
import "./app.css";

export const metadata: Metadata = {
  title: "Familion App — Family & Personal Finance Ledger",
  description:
    "Run the full Familion GPUI application directly in your browser via WebAssembly.",
};

export default function AppHostLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return <>{children}</>;
}
