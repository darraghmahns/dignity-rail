import "./globals.css";
import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Dignity Rail Merchant App",
  description: "Merchant redemption surface for aid vouchers."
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

