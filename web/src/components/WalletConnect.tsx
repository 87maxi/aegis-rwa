'use client';

import { useState, useCallback, useMemo } from 'react';
import Image from 'next/image';
import { useWallet, useConnection } from '@solana/wallet-adapter-react';
import { useWalletLogger } from '@/hooks/useWalletLogger';
import { useEthereumShield } from '@/hooks/useEthereumShield';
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
  const {
    connected,
    connecting,
    publicKey,
    wallet,
    wallets,
    connect,
    disconnect,
    select,
  } = useWallet();

  const { connection } = useConnection();
  const logger = useWalletLogger();
  const ethereumShield = useEthereumShield();

  const [showDropdown, setShowDropdown] = useState(false);
  const [connectingState, setConnectingState] = useState(false);

  const shortAddress = useMemo(() => {
    if (!publicKey) return '';
    const addr = typeof publicKey === 'string' ? publicKey : publicKey.toString();
    return `${addr.slice(0, 4)}...${addr.slice(-4)}`;
  }, [publicKey]);

  const handleConnect = useCallback(async (walletName: string) => {
    setConnectingState(true);
    setShowDropdown(false);
    try {
      logger.logConnection({
        wallet: walletName,
        status: 'connecting',
      });

      select(walletName as WalletName);
      await connect();

      logger.logConnection({
        wallet: walletName,
        status: 'connected',
        publicKey: publicKey,
      });
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      logger.logError({
        category: 'wallet',
        message: 'Connection failed',
        error: err,
        context: { wallet: walletName },
      });
      console.error('[WalletConnect] Error:', err);
    } finally {
      setConnectingState(false);
    }
  }, [connect, select, publicKey, logger]);

  const handleDisconnect = useCallback(async () => {
    await disconnect();
    logger.logConnection({
      wallet: wallet?.adapter.name || null,
      status: 'disconnected',
      publicKey: null,
    });
    setShowDropdown(false);
  }, [disconnect, wallet, logger]);

  if (!connected) {
    return (
      <div className="relative">
        <button
          onClick={() => !connectingState && setShowDropdown(!showDropdown)}
          disabled={connectingState}
          className="px-4 py-2.5 rounded-lg bg-gradient-to-r from-violet-500 to-cyan-500 text-white font-medium hover:opacity-90 transition-opacity flex items-center gap-2 shadow-lg disabled:opacity-50 disabled:cursor-not-allowed"
        >
          {connectingState ? (
            <>
              <svg className="animate-spin h-5 w-5" viewBox="0 0 24 24">
                <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" fill="none" />
                <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z" />
              </svg>
              Connecting...
            </>
          ) : (
            <>
              <svg className="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m0 0v2m0-2h2m-2 0H10m10-6a4 4 0 00-4-4H8a4 4 0 00-4 4v2a4 4 0 004 4h8a4 4 0 004-4V9z" />
              </svg>
              Connect Wallet
            </>
          )}
        </button>

        {showDropdown && (
          <div className="absolute right-0 mt-2 w-64 rounded-xl bg-surface-raised/95 backdrop-blur-xl border border-surface-border shadow-2xl z-50 overflow-hidden">
            <div className="p-2">
              <p className="text-xs text-foreground-muted px-3 py-2 uppercase tracking-wider">Select wallet</p>
              {wallets.length > 0 ? (
                wallets.map((w) => {
                  const option = WALLET_OPTIONS[w.adapter.name];
                  return (
                    <button
                      key={w.adapter.name}
                      onClick={() => handleConnect(w.adapter.name)}
                      className="w-full flex items-center gap-3 px-3 py-2.5 rounded-lg hover:bg-surface-hover transition-colors text-left disabled:opacity-50"
                      disabled={connectingState}
                    >
                      <span className="text-xl">{option?.icon || '💼'}</span>
                      <span className="text-foreground font-medium">{w.adapter.name}</span>
                      {w.adapter.icon && (
                        <Image src={w.adapter.icon} alt={w.adapter.name} width={20} height={20} className="ml-auto" />
                      )}
                    </button>
                  );
                })
              ) : (
                <div className="px-3 py-4 text-center text-foreground-muted text-sm">
                  No wallet extensions detected
                  <div className="mt-2 text-xs text-foreground-muted/70">
                    Install Phantom or Solflare
                  </div>
                </div>
              )}
            </div>
            <div className="px-3 py-2 border-t border-surface-border">
              <a
                href="https://phantom.app/"
                target="_blank"
                rel="noopener noreferrer"
                className="text-xs text-primary hover:text-primary-light transition-colors"
              >
                Need a wallet? &rarr;
              </a>
            </div>
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="flex items-center gap-2">
      <div className="flex items-center gap-2 px-3 py-2 rounded-lg bg-surface-secondary border border-surface-border">
        <div className="w-2 h-2 rounded-full bg-success animate-pulse" />
        <span className="text-sm font-mono text-foreground-secondary">{shortAddress}</span>
        {wallet && (
          <span className="text-xs text-foreground-muted">{wallet.adapter.name}</span>
        )}
      </div>
      <button
        onClick={handleDisconnect}
        className="px-3 py-2 rounded-lg bg-error/10 text-error hover:bg-error/20 transition-colors text-sm"
      >
        Disconnect
      </button>
    </div>
  );
}
