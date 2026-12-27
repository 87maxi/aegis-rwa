/**
 * Wallet Abstraction Layer - Public API
 *
 * Centralized exports for the wallet provider system.
 * All wallet-related imports should come from this module.
 *
 * NOTE: To avoid Next.js serialization issues, the WalletContext only includes
 * basic connection state and actions. Advanced features like logging and
 * Ethereum conflict detection are available via hooks:
 * - useWalletLogger() - for wallet logging
 * - useEthereumShield() - for Ethereum conflict detection
 */

// ============================================================================
// Types
// ============================================================================

export type {
  WalletStatus,
  WalletInfo,
  ConnectionResult,
  TransactionResult,
  TransactionBuildData,
  LogLevel,
  LogCategory,
  LogEntry,
  LoggerOptions,
  ConnectionEvent,
  TransactionEvent,
  NetworkEvent,
  ErrorEvent,
  ConflictStatus,
  InjectedProvider,
  WalletContextType,
} from './types';

// ============================================================================
// Provider and Hook
// ============================================================================

export { WalletProvider, useWalletContext, useWalletContextSafe } from './WalletProvider';

// ============================================================================
// Hooks - Preferred API
// ============================================================================

export { useWalletLogger } from '@/hooks/useWalletLogger';
export { useEthereumShield } from '@/hooks/useEthereumShield';
export { useWalletManager } from '@/hooks/useWalletManager';
