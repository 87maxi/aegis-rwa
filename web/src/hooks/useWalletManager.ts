/**
 * useWalletManager Hook - Refactored Version
 *
 * FIXED: Use useWalletLogger hook instead of WalletLogger class instance
 * 
 * Problem Solved:
 * - Previously: Direct instantiation of WalletLogger class in hook
 * - This caused serialization issues when passed through context
 * - Solution: Use useWalletLogger() hook that returns a plain object
 * 
 * This hook wraps @solana/wallet-adapter-react and provides:
 * - Reliable wallet selection with proper async handling
 * - Connection state tracking
 * - Error handling with descriptive messages
 * - Detailed logging for diagnostics
 */

'use client';

import { useCallback, useEffect, useState, useRef, useMemo } from 'react';
import { useWallet } from '@solana/wallet-adapter-react';
import type { WalletName } from '@solana/wallet-adapter-base';

// Use the hook instead of directly instantiating the class
import { useWalletLogger } from '@/hooks/useWalletLogger';

/**
 * Custom hook for managing Solana wallet connections.
 *
 * Fase 2 - Simplificado:
 * - Sin polling en connectToWallet (conexión directa)
 * - Un solo useEffect de conexión (sin race conditions)
 * - Sin auto-connect redundante
 * - Estado basado en pendingWallet
 */
export function useWalletManager() {
  const {
    connected,
    publicKey,
    connecting,
    disconnect,
    connect,
    wallets,
    select,
    wallet,
  } = useWallet();

  // Track the wallet we're trying to connect to
  const [pendingWallet, setPendingWallet] = useState<WalletName | null>(null);
  const [selectedWalletName, setSelectedWalletName] = useState<WalletName | null>(null);
  const [lastError, setLastError] = useState<Error | null>(null);

  // Ref for logging previous state
  const lastConnectionStateRef = useRef({ connected, connecting, wallet: wallet?.adapter.name });

  // Use hook instead of class instance - this avoids serialization issues
  const logger = useWalletLogger(
    process.env.NODE_ENV !== 'production',
    process.env.NODE_ENV === 'production' ? 'info' : 'debug'
  );

  // ============================================================
  // Connection state logging via WalletLogger
  // ============================================================
  useEffect(() => {
    const currentState = { connected, connecting, wallet: wallet?.adapter.name };
    const stateChanged =
      currentState.connected !== lastConnectionStateRef.current.connected ||
      currentState.connecting !== lastConnectionStateRef.current.connecting ||
      currentState.wallet !== lastConnectionStateRef.current.wallet;

    if (stateChanged) {
      if (currentState.connected) {
        logger.logConnection({
          wallet: currentState.wallet || 'unknown',
          status: 'connected',
          publicKey: publicKey.toString(),
        });
        // Clear pending wallet when connected
        setPendingWallet(null);
      } else if (currentState.connecting) {
        logger.logConnection({
          wallet: currentState.wallet || pendingWallet || 'unknown',
          status: 'connecting',
        });
      } else if (lastConnectionStateRef.current.connected && !currentState.connected) {
        logger.logConnection({
          wallet: lastConnectionStateRef.current.wallet || 'unknown',
          status: 'disconnected',
        });
      }

      lastConnectionStateRef.current = currentState;
    }
  }, [connected, connecting, wallet, publicKey, pendingWallet, logger]);

  /**
   * Connect to a specific wallet
   * Now uses reactive state based on connected/connecting from wallet-adapter
   * instead of manual polling
   */
  const connectToWallet = useCallback(async (walletName: WalletName): Promise<boolean> => {
    setPendingWallet(walletName);
    setLastError(null);

    try {
      // Use microtask to avoid timer queue interference with certain wallets
      await Promise.resolve();

      // Select wallet
      select(walletName);
      setSelectedWalletName(walletName);

      // Connect - wallet-adapter handles the popup/connection
      await connect();

      // Connection state will be updated by wallet-adapter useEffect above
      // No manual polling needed - the hook reactivity handles state changes
      logger.debug('wallet', `Connection initiated for ${walletName}`, { pendingWallet: walletName });

      // Set pending wallet cleared when connected (handled by useEffect)
      return true; // Connection initiated successfully
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Unknown error';
      const errorMessage = err instanceof Error ? err : new Error(message);
      setLastError(errorMessage);

      logger.logError({
        category: 'wallet',
        message: `Connection failed for ${walletName}`,
        error: err,
        context: { walletName, connected, publicKey },
      });

      setPendingWallet(null);
      return false;
    }
  }, [connect, select, publicKey, logger]);

  /**
   * Disconnect from current wallet
   */
  const handleDisconnect = useCallback(async () => {
    try {
      await disconnect();
      setPendingWallet(null);
      setSelectedWalletName(null);

      logger.logConnection({
        wallet: wallet?.adapter.name || null,
        status: 'disconnected',
        publicKey: null,
      });
    } catch (err) {
      logger.logError({
        category: 'wallet',
        message: 'Disconnect failed',
        error: err,
      });
      throw err;
    }
  }, [disconnect, wallet, logger]);

  /**
   * Select a wallet without connecting
   */
  const selectWallet = useCallback((walletName: WalletName) => {
    select(walletName);
    setSelectedWalletName(walletName);
    setPendingWallet(null);

    logger.debug('wallet', `Selected wallet: ${walletName}`);
  }, [select, logger]);

  return {
    connected,
    connecting,
    publicKey,
    wallet: wallet?.adapter.name || null,
    availableWallets: wallets.map((w) => w.adapter.name),
    selectedWallet: selectedWalletName,
    pendingWallet,
    lastError,
    connectToWallet,
    disconnect: handleDisconnect,
    selectWallet,
    logger,
  };
}
