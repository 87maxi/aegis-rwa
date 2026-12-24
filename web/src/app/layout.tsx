import type { Metadata } from "next";
import { Inter, JetBrains_Mono } from "next/font/google";
import { SolanaProvider } from "@/providers/SolanaProvider";
import { NotificationContainer } from "@/components/NotificationContainer";
import { NetworkStatus } from "@/components/NetworkStatus";
import { ClientOnly } from "@/components/ClientOnly";
import { WalletDebugPanel } from "@/components/WalletDebugPanel";
import { ReactQueryProvider } from "@/providers/ReactQueryProvider";
import "./globals.css";

const inter = Inter({
  variable: "--font-inter",
  subsets: ["latin"],
  display: "swap",
});

const jetbrainsMono = JetBrains_Mono({
  variable: "--font-jetbrains-mono",
  subsets: ["latin"],
  display: "swap",
});

export const metadata: Metadata = {
  title: "Solana RWA Token Platform",
  description: "Create and manage compliant security tokens on Solana blockchain with built-in KYC/AML compliance, transfer restrictions, and regulatory controls.",
  keywords: ["solana", "rwa", "tokenization", "security-tokens", "compliance", "kyc", "aml"],
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" suppressHydrationWarning>
      <body
        className={`${inter.variable} ${jetbrainsMono.variable} antialiased`}
      >
        <ReactQueryProvider>
          <SolanaProvider network={(process.env.NEXT_PUBLIC_SOLANA_NETWORK as 'localnet' | 'devnet' | 'mainnet') || 'localnet'}>
            <ClientOnly fallback={children}>
              {children}
            </ClientOnly>
            <ClientOnly fallback={<div className="fixed top-4 right-4 z-50" />}>
              <NotificationContainer />
            </ClientOnly>
            <ClientOnly fallback={<div className="fixed top-4 right-20 z-50 w-48 h-10" />}>
              <NetworkStatus />
            </ClientOnly>
            <ClientOnly fallback={<div className="fixed bottom-4 right-4 z-[9999]" />}>
              <WalletDebugPanel />
            </ClientOnly>
          </SolanaProvider>
        </ReactQueryProvider>
      </body>
    </html>
  );
}
