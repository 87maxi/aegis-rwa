/**
 * EthereumShieldHook - Client-side Ethereum conflict detection
 *
 * Provides a client-side hook for Ethereum conflict detection that avoids
 * serialization issues with Server Components.
 *
 * This hook should be used in Client Components to avoid Next.js
 * serialization errors when passing class instances between
 * Server and Client Components.
 */

'use client';

import { useCallback, useRef, useState, useEffect } from 'react';
import type { ConflictStatus, InjectedProvider } from '../wallet/types';

/**
 * Hook to create a client-side Ethereum conflict detector
 * This returns a serializable interface for Ethereum conflict detection
 */
export function useEthereumShield() {
  const [providers, setProviders] = useState<InjectedProvider[]>([]);
  const [hasConflict, setHasConflict] = useState(false);
  const [overrideCount, setOverrideCount] = useState(0);
  const [isInitialized, setIsInitialized] = useState(false);
  const originalEthereum = useRef<any>(null);
  const checkInterval = useRef<NodeJS.Timeout | null>(null);

  /**
   * Detect providers via EIP-6963
   */
  const detectEIP6963Providers = useCallback(() => {
    if (typeof window === 'undefined') return;

    const walletStandardProviders = (window as any).__SOLANA_WALLET_STANDARD_PROVIDERS__;
    if (walletStandardProviders) {
      const providersArray = Array.isArray(walletStandardProviders)
        ? walletStandardProviders
        : Object.values(walletStandardProviders);

      providersArray.forEach((provider: any) => {
        if (provider && provider.info) {
          const existing = providers.find(
            (p) => p.rdns === provider.info.rdns || p.name === provider.info.name
          );

          if (!existing) {
            setProviders((prev) => [
              ...prev,
              {
                name: provider.info.name || 'Unknown Wallet Standard Provider',
                type: 'wallet-standard',
                icon: provider.info.icon,
                rdns: provider.info.rdns,
              },
            ]);
          }
        }
      });
    }
  }, [providers]);

  /**
   * Detect Solana-specific providers
   */
  const detectSolanaProviders = useCallback(() => {
    if (typeof window === 'undefined') return;

    const solana = (window as any).solana;
    if (solana) {
      const name = solana.isPhantom
        ? 'Phantom'
        : solana.isSolflare
        ? 'Solflare'
        : solana.isBackpack
        ? 'Backpack'
        : 'Unknown Solana Provider';

      const exists = providers.find((p) => p.name === name);
      if (!exists) {
        setProviders((prev) => [...prev, { name, type: 'solana' }]);
      }
    }
  }, [providers]);

  /**
   * Detect Ethereum providers
   */
  const detectEthereumProviders = useCallback(() => {
    if (typeof window === 'undefined') return;

    const ethereum = (window as any).ethereum;
    if (ethereum) {
      const name = ethereum.isPhantom
        ? 'Phantom (Ethereum)'
        : ethereum.isMetaMask
        ? 'MetaMask'
        : ethereum.isCoinbaseWallet
        ? 'Coinbase Wallet'
        : ethereum.isBraveWallet
        ? 'Brave Wallet'
        : 'Unknown Ethereum Provider';

      const exists = providers.find((p) => p.name === name);
      if (!exists) {
        setProviders((prev) => [...prev, { name, type: 'ethereum' }]);
      }
    }
  }, [providers]);

  /**
   * Monitor window.ethereum changes
   */
  const monitorEthereumChanges = useCallback(() => {
    if (typeof window === 'undefined') return;

    originalEthereum.current = (window as any).ethereum;

    checkInterval.current = setInterval(() => {
      const currentEthereum = (window as any).ethereum;
      if (currentEthereum !== originalEthereum.current) {
        setOverrideCount((c) => c + 1);
        originalEthereum.current = currentEthereum;

        console.warn('[Wallet] [ethereum] window.ethereum was overridden', {
          overrideCount: overrideCount + 1,
        });

        detectEthereumProviders();
      }
    }, 2000);
  }, [detectEthereumProviders, overrideCount]);

  /**
   * Initialize the shield
   */
  const initialize = useCallback(() => {
    if (isInitialized) return;

    detectEIP6963Providers();
    detectSolanaProviders();
    detectEthereumProviders();
    monitorEthereumChanges();

    setIsInitialized(true);
  }, [isInitialized, detectEIP6963Providers, detectSolanaProviders, detectEthereumProviders, monitorEthereumChanges]);

  /**
   * Get conflict status
   */
  const getConflictStatus = useCallback((): ConflictStatus => {
    const ethereumProviders = providers.filter((p) => p.type === 'ethereum');
    const hasConflicts = ethereumProviders.length > 1 || overrideCount > 0;

    let recommendation = 'No conflicts detected';
    if (hasConflicts) {
      if (ethereumProviders.length > 1) {
        recommendation = 'Multiple Ethereum providers detected. Consider disabling unused wallets.';
      } else if (overrideCount > 0) {
        recommendation = 'window.ethereum was overridden. This may cause intermittent issues.';
      }
    }

    return {
      hasConflict: hasConflicts,
      providers: providers.map((p) => p.name),
      recommendation,
    };
  }, [providers, overrideCount]);

  /**
   * Clean up
   */
  const cleanup = useCallback(() => {
    if (checkInterval.current) {
      clearInterval(checkInterval.current);
      checkInterval.current = null;
    }
  }, []);

  // Initialize on mount
  useEffect(() => {
    initialize();

    return () => {
      cleanup();
    };
  }, [initialize, cleanup]);

  return {
    providers,
    hasConflict,
    overrideCount,
    isInitialized,
    getConflictStatus,
    getInjectedProviders: () => [...providers],
    isShielded: () => isInitialized,
    logStatus: () => {
      const status = getConflictStatus();
      console.info('[Wallet] [ethereum] Shield Status', {
        initialized: isInitialized,
        hasConflict: status.hasConflict,
        providers: status.providers,
        overrideCount,
        recommendation: status.recommendation,
      });
    },
    initialize,
    cleanup,
  };
}
