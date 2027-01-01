/**
 * useWalletManager Hook
 *
 * This hook provides a simplified interface for managing wallet connections
 * across different Solana wallet adapters.
 *
 * @deprecated This hook is deprecated. Use @solana/wallet-adapter-react hooks directly.
 * For modern implementation, see useSolanaTransaction.ts for transaction management.
 *
 * @example
 * ```typescript
 * const { connectToWallet, disconnect, selectWallet } = useWalletManager();
 * ```
 */

import { useState, useCallback } from 'react';
import { useWallet, WalletContextState } from '@solana/wallet-adapter-react';
import { useWalletLogger, WalletLogEntry } from './useWalletLogger';

/**
 * Props for useWalletManager configuration
 */
export interface UseWalletManagerProps {
  /** Optional callback when connection succeeds */
  onConnect?: (publicKey: string) => void;
  /** Optional callback when connection fails */
  onDisconnect?: () => void;
  /** Optional callback when wallet changes */
  onWalletChange?: (walletName?: string) => void;
}

/**
 * Return type for useWalletManager hook
 */
export interface UseWalletManagerReturn {
  /** Current connected public key */
  publicKey: string | null;
  /** Wallet connection state */
  connected: boolean;
  /** Current wallet name */
  currentWallet: string | null;
  /** Connect to wallet function */
  connectToWallet: () => Promise<void>;
  /** Disconnect from wallet */
  disconnect: () => void;
  /** Select specific wallet type */
  selectWallet: (walletName: string) => void;
  /** Check if specific wallet is available */
  isWalletAvailable: (walletName: string) => boolean;
  /** List of available wallets */
  availableWallets: string[];
  /** Pending wallet selection */
  pendingWallet: string | null;
  /** Connection loading state */
  connecting: boolean;
  /** Connection error */
  connectionError: string | null;
}

/**
 * useWalletManager Hook - Simplified wallet management
 *
 * @deprecated Use @solana/wallet-adapter-react hooks directly for better type safety
 * and modern Solana wallet patterns.
 *
 * This hook provides a unified interface for:
 * - Connecting to any supported Solana wallet
 * - Managing multiple wallet connections
 * - Tracking connection state and errors
 *
 * @param props Configuration options
 * @returns Wallet management functions and state
 */
export function useWalletManager(props?: UseWalletManagerProps): UseWalletManagerReturn {
  const wallet: WalletContextState = useWallet();
  const { logConnection, logError, logWalletChange } = useWalletLogger();
  
  const [connecting, setConnecting] = useState(false);
  const [connectionError, setConnectionError] = useState<string | null>(null);
  const [pendingWallet, setPendingWallet] = useState<string | null>(null);

  // Log initial connection state
  if (wallet.connected) {
    logConnection({
      publicKey: wallet.publicKey?.toString() ?? null,
      walletType: (wallet.wallet as any)?.name ?? null,
      timestamp: new Date().toISOString(),
    });
  }

  // Connect to wallet
  const connectToWallet = useCallback(async () => {
    setConnecting(true);
    setConnectionError(null);

    try {
      await wallet.connect();

      if (wallet.publicKey) {
        logConnection({
          publicKey: wallet.publicKey.toString(),
          walletType: (wallet.wallet as any)?.name ?? null,
          timestamp: new Date().toISOString(),
        });

        props?.onConnect?.(wallet.publicKey.toString());
      }
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : 'Unknown connection error';
      setConnectionError(errorMessage);
      logError({
        errorType: 'connection',
        errorMessage,
        timestamp: new Date().toISOString(),
      });
      
      props?.onDisconnect?.();
    } finally {
      setConnecting(false);
    }
  }, [wallet, props, logConnection, logError]);

  // Disconnect from wallet
  const disconnect = useCallback(() => {
    wallet.disconnect();

    logConnection({
      publicKey: null,
      walletType: null,
      timestamp: new Date().toISOString(),
      action: 'disconnect',
    });

    props?.onDisconnect?.();
  }, [wallet, props, logConnection]);

  // Select specific wallet
  const selectWallet = useCallback((walletName: string) => {
    setPendingWallet(walletName);

    logWalletChange({
      previousWallet: ((wallet.wallet as any)?.name ?? null) as any,
      newWallet: walletName,
      timestamp: new Date().toISOString(),
    });
  }, [wallet.wallet, logWalletChange]);

  // Check if wallet is available
  const isWalletAvailable = useCallback((walletName: string): boolean => {
    return wallet.wallets.some(w => (w as any).name === walletName);
  }, [wallet.wallets]);

  // Get available wallets list
  const availableWallets: string[] = wallet.wallets.map(w => (w as any).name);

  return {
    publicKey: wallet.publicKey?.toString() ?? null,
    connected: wallet.connected,
    currentWallet: ((wallet.wallet as any)?.name ?? null) as any,
    connectToWallet,
    disconnect,
    selectWallet,
    isWalletAvailable,
    availableWallets,
    pendingWallet,
    connecting,
    connectionError,
  };
}

// Legacy export for backward compatibility
export { useWalletManager as deprecatedUseWalletManager };
