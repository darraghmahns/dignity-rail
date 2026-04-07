import "./globals.css";
import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Dignity Rail Recipient",
  description: "Recipient claim and support surface."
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

