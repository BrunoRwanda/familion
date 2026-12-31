import type { Metadata } from "next";
import { Anton, Bai_Jamjuree, Plus_Jakarta_Sans } from "next/font/google";
import { Toaster } from "@/components/ui/toast";
import "./globals.css";

const anton = Anton({
  subsets: ["latin"],
  weight: "400",
  variable: "--font-anton",
  display: "swap",
});

const jakarta = Plus_Jakarta_Sans({
  subsets: ["latin"],
  weight: ["400", "500", "600", "700", "800"],
  variable: "--font-jakarta",
  display: "swap",
});

const baiJamjuree = Bai_Jamjuree({
  subsets: ["latin"],
  weight: ["400", "500", "600", "700"],
  variable: "--font-bai-jamjuree",
  display: "swap",
});

export const metadata: Metadata = {
  title: "Familion — Shared Family Vaults, Private Personal Budgets",
  description:
    "Multi-tenant family and personal financial accountability. Pool shared household goals, log informal loans and cash handovers with clear audit trails, and keep personal budgets private.",
  icons: {
    icon: "/branding/icon.png",
  },
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html
      lang="en"
      data-scroll-behavior="smooth"
      className={`${anton.variable} ${jakarta.variable} ${baiJamjuree.variable}`}
      suppressHydrationWarning
    >
      <body
        className="min-h-screen bg-editorial-canvas text-editorial-ink antialiased"
        suppressHydrationWarning
      >
        <Toaster>{children}</Toaster>
      </body>
    </html>
  );
}
