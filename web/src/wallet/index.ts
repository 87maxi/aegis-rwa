/**
 * Wallet Exports
 *
 * Central exports for wallet-related functionality.
 *
 * Core functionality:
 * - WalletProvider - Solana wallet connection provider
 * - useWalletContext - Access wallet state from components
 * - useWalletManager - Manage wallet connections
 *
 * NOTE: Logging and Ethereum conflict detection are available
 * via direct use of @solana/wallet-adapter-react hooks.
 */

// Wallet Provider
export { WalletProvider, useWalletContext, useWalletContextSafe } from './WalletProvider';

// Wallet Manager Hook
export { useWalletManager } from './useWalletManager';

// Wallet Types
export * from './types';

// Wallet Helpers
export * from './index';
