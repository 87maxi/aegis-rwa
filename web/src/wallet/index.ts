/**
 * Wallet Abstraction Layer - Public API
 *
 * Centralized exports for the wallet provider system.
 * All wallet-related imports should come from this module.
 *
 * NOTE: Classes (WalletLogger, EthereumShield) have been moved to hooks
 * to avoid Next.js serialization issues with Server/Client Components.
 * Use the hooks instead:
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
  WalletLoggerInterface,
  EthereumShieldInterface,
} from './types';

// ============================================================================
// Classes - DEPRECATED, use hooks instead
// ============================================================================
// These are kept for backwards compatibility but should not be used directly
// in new code. Use the hooks in src/hooks/ instead.

/** @deprecated Use useWalletLogger() hook instead */
export { WalletLogger } from './logger';

/** @deprecated Use useEthereumShield() hook instead */
export { EthereumShield } from './ethereum-shield';

// ============================================================================
// Provider and Hook
// ============================================================================

export { WalletProvider, useWalletContext, useWalletContextSafe } from './WalletProvider';

// ============================================================================
// Hooks
// ============================================================================

export { useWalletLogger } from '@/hooks/useWalletLogger';
export { useEthereumShield } from '@/hooks/useEthereumShield';
export { useWalletManager } from '@/hooks/useWalletManager';
