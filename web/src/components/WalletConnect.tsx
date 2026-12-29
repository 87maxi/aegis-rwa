/**
 * WalletConnect Component
 *
 * Clean wallet connection component using @solana/wallet-adapter-react hooks.
 *
 * Features:
 * - Connect to available wallets (Phantom, Solflare, etc.)
 * - Display wallet address (shored)
 * - Disconnect functionality
 * - Responsive dropdown UI
 *
 * Usage:
 *   <WalletConnect />
 */

'use client';

import { useState, useCallback, useMemo } from 'react';
import Image from 'next/image';
import { useWallet, useConnection } from '@solana/wallet-adapter-react';
import { useWalletManager } from '@/hooks/useWalletManager';
import type { WalletName } from '@solana/wallet-adapter-base';

interface WalletOption {
  name: string;
  icon: string;
}

const WALLET_OPTIONS: Record<string, WalletOption> = {
  Phantom: { name: 'Phantom', icon: '🟣' },
  Solflare: { name: 'Solflare', icon: '🔴' },
  Ledger: { name: 'Ledger', icon: '⚫' },
  Trezor: { name: 'Trezor', icon: '🟡' },
  Coinbase: { name: 'Coinbase', icon: '🔵' },
};

export function WalletConnect() {
  const { connected, publicKey, wallet, wallets } = useWallet();
  const { connection } = useConnection();
  const { connectToWallet, disconnect, selectWallet, pendingWallet } = useWalletManager();

  const [showDropdown, setShowDropdown] = useState(false);

  const shortAddress = useMemo(() => {
    if (!publicKey) return '';
    const addr = typeof publicKey === 'string' ? publicKey : publicKey.toString();
    return `${addr.slice(0, 4)}...${addr.slice(-4)}`;
  }, [publicKey]);

  const handleConnect = useCallback(async (walletName: string) => {
    setShowDropdown(false);
    const success = await connectToWallet(walletName as WalletName);
    
    if (!success && typeof console !== 'undefined') {
      console.error(`Failed to connect to ${walletName}`);
    }
  }, [connectToWallet]);

  const handleDisconnect = useCallback(async () => {
    setShowDropdown(false);
    await disconnect();
  }, [disconnect]);

  const handleSelectWallet = useCallback((walletName: string) => {
    selectWallet(walletName as WalletName);
  }, [selectWallet]);

  const availableWallets = useMemo(() => {
    return wallets
      .filter((w) => {
        // Filter to show only supported wallets
        const supportedNames = ['Phantom', 'Solflare', 'Coinbase', 'Ledger', 'Trezor', 'Backpack'];
        return supportedNames.includes(w.adapter.name);
      })
      .map((w) => ({
        name: w.adapter.name,
        icon: WALLET_OPTIONS[w.adapter.name]?.icon || '🔹',
      }));
  }, [wallets]);

  const isConnecting = useMemo(() => {
    return connected && pendingWallet !== null;
  }, [connected, pendingWallet]);

  if (connected) {
    return (
      <div className="relative">
        <button
          onClick={handleDisconnect}
          className="flex items-center gap-2 px-4 py-2 bg-gradient-to-r from-primary to-secondary rounded-lg text-white hover:opacity-90 transition-opacity"
        >
          <span className="w-2 h-2 bg-green-500 rounded-full animate-pulse" />
          <span className="font-semibold">{shortAddress}</span>
        </button>
      </div>
    );
  }

  return (
    <div className="relative">
      <button
        onClick={() => setShowDropdown(!showDropdown)}
        disabled={isConnecting}
        className={`flex items-center gap-2 px-4 py-2 rounded-lg transition-all ${
          isConnecting
            ? 'bg-gray-100 text-gray-500 cursor-not-allowed'
            : 'bg-gradient-to-r from-primary to-secondary text-white hover:opacity-90'
        }`}
      >
        {isConnecting ? (
          <>
            <div className="w-2 h-2 bg-yellow-500 rounded-full animate-ping" />
            <span className="font-semibold">Connecting...</span>
          </>
        ) : (
          <>
            <span className="text-lg">🔗</span>
            <span className="font-semibold">Connect Wallet</span>
          </>
        )}
      </button>

      {showDropdown && (
        <div className="absolute right-0 mt-2 w-64 bg-white dark:bg-gray-800 rounded-lg shadow-xl border border-gray-200 dark:border-gray-700 p-4 z-50">
          <div className="mb-4">
            <h3 className="text-sm font-semibold text-gray-700 dark:text-gray-300 mb-2">
              Select Wallet
            </h3>
            <p className="text-xs text-gray-500 dark:text-gray-400">
              Choose a wallet to connect to Solana RWA
            </p>
          </div>

          <div className="space-y-2">
            {availableWallets.map((wallet) => (
              <button
                key={wallet.name}
                onClick={() => handleSelectWallet(wallet.name)}
                className="w-full flex items-center gap-3 px-3 py-2 bg-gray-50 dark:bg-gray-700 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-600 transition-colors"
              >
                <span className="text-2xl">{wallet.icon}</span>
                <span className="font-medium text-gray-900 dark:text-gray-100">
                  {wallet.name}
                </span>
                {wallet.name === 'Phantom' && (
                  <span className="ml-auto text-xs bg-blue-100 dark:bg-blue-900 text-blue-800 dark:text-blue-200 px-2 py-0.5 rounded">
                    Popular
                  </span>
                )}
              </button>
            ))}
          </div>

          <div className="mt-4 pt-4 border-t border-gray-200 dark:border-gray-700">
            <p className="text-xs text-gray-500 dark:text-gray-400 text-center">
              By connecting, you agree to our{' '}
              <a href="/terms" className="text-primary hover:underline">
                Terms of Service
              </a>
            </p>
          </div>
        </div>
      )}

      {/* Backdrop */}
      {showDropdown && (
        <div
          className="fixed inset-0 z-40"
          onClick={() => setShowDropdown(false)}
        />
      )}
    </div>
  );
}
