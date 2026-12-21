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

// NOTE: WalletLoggerInterface and EthereumShieldInterface are deprecated
// as the logger and shield are now accessed via hooks, not context.
// Kept for backwards compatibility.
export type { WalletLoggerInterface } from './types';
export type { EthereumShieldInterface } from './types';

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
// Hooks - Preferred API
// ============================================================================

export { useWalletLogger } from '@/hooks/useWalletLogger';
export { useEthereumShield } from '@/hooks/useEthereumShield';
export { useWalletManager } from '@/hooks/useWalletManager';
