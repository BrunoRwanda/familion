import type { Metadata } from "next";
import { Archivo } from "next/font/google";
import { Toaster } from "@/components/ui/toast";
import "./globals.css";

const archivo = Archivo({
  subsets: ["latin"],
  weight: ["400", "600", "700", "900"],
  variable: "--font-archivo",
});

export const metadata: Metadata = {
  title: "Familion",
  description: "Offline-first bilingual family financial accountability platform.",
  icons: {
    icon: "/branding/icon.png",
  },
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en" className={`${archivo.variable} dark`} suppressHydrationWarning>
      <body className="min-h-screen bg-background text-foreground antialiased">
        <Toaster>{children}</Toaster>
      </body>
    </html>
  );
}
