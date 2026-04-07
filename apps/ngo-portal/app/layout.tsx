import "./globals.css";
import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Dignity Rail NGO Portal",
  description: "Campaign management and reporting for aid voucher programs."
};

export default function RootLayout({
  children
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}

