/**
 * WalletProvider - Minimal Refactored Version
 *
 * CRITICAL FIX: This provider is now a minimal wrapper that ONLY provides
 * basic connection state. NO functions, NO logger, NO ethereumShield.
 *
 * Previous problems:
 * - Logger/ethereumShield classes caused serialization errors
 * - Functions in contextValue captured non-serializable closures
 * - useWalletLogger/useEthereumShield hooks can't be used in provider
 *
 * Solution:
 * - Context contains ONLY primitives (status, publicKey, connected, etc.)
 * - Functions removed entirely - use @solana/wallet-adapter-react hooks directly
 * - Logger/EthereumShield available via useWalletLogger()/useEthereumShield() hooks
 *
 * Usage pattern in components:
 * ```tsx
 * import { useWallet, useConnection } from '@solana/wallet-adapter-react';
 * import { useWalletLogger } from '@/hooks/useWalletLogger';
 * import { useEthereumShield } from '@/hooks/useEthereumShield';
 *
 * const { connected, publicKey } = useWallet();
 * const logger = useWalletLogger();
 * ```
 */

'use client';

import React, { createContext, useContext, useMemo, useState } from 'react';
import { useWallet, useConnection } from '@solana/wallet-adapter-react';
import type { WalletContextType, WalletStatus, WalletInfo, NetworkType } from './types';
import { getNetworkFromUrl } from '@/config/solana';

// ============================================================================
// Context
// ============================================================================

const WalletContext = createContext<WalletContextType | null>(null);

/**
 * Hook to access the wallet context (throws if not available)
 */
export function useWalletContext(): WalletContextType {
  const context = useContext(WalletContext);
  if (!context) {
    throw new Error('useWalletContext must be used within a WalletProvider');
  }
  return context;
}

/**
 * Hook to safely access the wallet context (returns null if not available)
 */
export function useWalletContextSafe(): WalletContextType | null {
  return useContext(WalletContext);
}

// ============================================================================
// Provider Component - Minimal Implementation
// ============================================================================

interface WalletProviderProps {
  children: React.ReactNode;
}

export function WalletProvider({ children }: WalletProviderProps) {
  // Solana wallet adapter hooks - these are the SOURCE of truth
  const {
    connected,
    connecting,
    publicKey,
    wallets,
    wallet,
  } = useWallet();

  const { connection } = useConnection();

  // Track wallet selection state
  const [currentWalletName, setCurrentWalletName] = useState<string | null>(null);

  // Derived state
  const status: WalletStatus = useMemo(() => {
    if (connected) return 'connected';
    if (connecting) return 'connecting';
    return 'disconnected';
  }, [connected, connecting]);

  const network: NetworkType = useMemo(() => {
    if (!connection) return 'localnet';
    return getNetworkFromUrl(connection.rpcEndpoint);
  }, [connection]);

  const endpoint = connection?.rpcEndpoint || 'http://localhost:8899';

  // Map wallet adapter wallets to our minimal WalletInfo type
  const availableWallets: Array<{
    name: string;
    icon: string | null;
    readyState: WalletInfo['adapter']['readyState'];
  }> = useMemo(() => {
    return wallets.map((w) => ({
      name: w.adapter.name,
      icon: w.adapter.icon || null,
      readyState: w.readyState,
    }));
  }, [wallets]);

  // ========================================================================
  // Context Value - CRITICAL: ONLY primitives, NO functions
  // ========================================================================
  const contextValue = useMemo<WalletContextType>(() => ({
    // Connection state - primitives only
    status,
    publicKey,
    connected,
    connecting,
    currentWallet: currentWalletName || wallet?.adapter.name || null,
    availableWallets,
    network,
    endpoint,
    // NOTE: connection available via @solana/wallet-adapter-react's useConnection hook
    // NOTE: logger available via useWalletLogger() hook
    // NOTE: ethereumShield available via useEthereumShield() hook
  }), [
    status,
    publicKey,
    connected,
    connecting,
    currentWalletName,
    wallet,
    availableWallets,
    network,
    connection,
  ]);

  return (
    <WalletContext.Provider value={contextValue}>
      {children}
    </WalletContext.Provider>
  );
}
