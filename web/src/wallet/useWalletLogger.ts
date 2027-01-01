/**
 * useWalletLogger Hook
 *
 * Utility hook for logging wallet connection events
 * Used by useWalletManager for debugging and analytics
 */

'use client';

import { useCallback } from 'react';

/**
 * Log entry for wallet connection events
 */
export interface WalletLogEntry {
  publicKey: string | null;
  walletType: string | null;
  timestamp: string;
  action?: 'connect' | 'disconnect' | 'change';
}

/**
 * Log entry for wallet errors
 */
export interface WalletErrorLogEntry {
  errorType: 'connection' | 'authorization' | 'transaction' | 'unknown';
  errorMessage: string;
  timestamp: string;
  context?: Record<string, unknown>;
}

/**
 * Log entry for wallet changes
 */
export interface WalletChangeLogEntry {
  previousWallet: string | null;
  newWallet: string | null;
  timestamp: string;
}

/**
 * useWalletLogger Hook - Logging utility for wallet events
 *
 * @returns Logging functions and state
 */
export function useWalletLogger() {
  /**
   * Log wallet connection event
   */
  const logConnection = useCallback((entry: WalletLogEntry) => {
    console.log('[WalletLogger] Connection:', {
      action: entry.action ?? 'connect',
      publicKey: entry.publicKey,
      walletType: entry.walletType,
      timestamp: entry.timestamp,
    });
  }, []);

  /**
   * Log wallet error
   */
  const logError = useCallback((entry: WalletErrorLogEntry) => {
    console.error('[WalletLogger] Error:', {
      errorType: entry.errorType,
      errorMessage: entry.errorMessage,
      timestamp: entry.timestamp,
      context: entry.context,
    });
  }, []);

  /**
   * Log wallet change event
   */
  const logWalletChange = useCallback((entry: WalletChangeLogEntry) => {
    console.log('[WalletLogger] Wallet Change:', {
      previousWallet: entry.previousWallet,
      newWallet: entry.newWallet,
      timestamp: entry.timestamp,
    });
  }, []);

  return {
    logConnection,
    logError,
    logWalletChange,
  };
}
