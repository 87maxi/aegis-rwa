/// <reference types="node" />

// Type definitions for window.solana (Solana Wallet Adapter)
// This file extends the Window interface to include Solana-specific properties

// Export types for wallet adapters (optional, for type safety)
export interface SolanaProvider {
  isPhantom?: boolean;
  isMetaMask?: boolean;
  isSolflare?: boolean;
  isTrustWallet?: boolean;
  isCoinbaseWallet?: boolean;
  isTally?: boolean;
  isPerawallet?: boolean;
  isFrontier?: boolean;
  isRabby?: boolean;
  isTrezor?: boolean;
  isLedger?: boolean;
  isWalletConnect?: boolean;
  isNightly?: boolean;
  isBackpack?: boolean;
  isSollet?: boolean;
  connect?(): Promise<{ publicKey: { toString(): string } }>;
  disconnect?(): Promise<void>;
  publicKey?: { toString(): string };
  signTransaction?: <T extends { signTransaction(tx: any): any }>(tx: T) => Promise<T>;
  signAllTransactions?: <T extends { signTransaction(tx: any): any }>(txs: T[]) => Promise<T[]>;
  signMessage?: (message: Uint8Array | string) => Promise<{ signature: Uint8Array }>;
  version?: string;
  provider?: any;
  autoApprove?: boolean;
}

// Global augmentation of Window interface
interface Window {
  solana?: SolanaProvider;
  ethereum?: any;
}

// No export needed - this is a global augmentation
export {};
