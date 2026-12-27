/**
 * useFreezeOperations.ts
 *
 * Hook para manejar operaciones de freeze/unfreeze de cuentas de tokens.
 * Proporciona funciones unificadas para congelar/descongelar wallets.
 *
 * MIGRADO: De solana-rwa.ts legacy a token-manager program
 */

'use client';

import React, { useCallback, useState } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey, Transaction } from '@solana/web3.js';
import { getAccount, getAssociatedTokenAddressSync } from '@solana/spl-token';
import { deriveFrozenPda } from '@/anchor/pdas';
import { PROGRAM_IDS } from '@/config/solana';

// ============================================================================
// Types
// ============================================================================

export interface FreezeResult {
  signature: string | null;
  loading: boolean;
  error: string | null;
  success: boolean;
}

export interface UseFreezeOperationsProps {
  tokenStatePda: PublicKey;
  currentAuthority: PublicKey;
  freezeAuthorityPda: PublicKey;
  network?: 'localnet' | 'devnet' | 'mainnet';
  onSuccess?: (signature: string) => void;
  onError?: (error: string) => void;
}

export interface FreezeOperationsReturn {
  freezeAccount: (walletAddress: string) => Promise<FreezeResult>;
  unfreezeAccount: (walletAddress: string) => Promise<FreezeResult>;
  loading: boolean;
  error: string | null;
  signature: string | null;
  reset: () => void;
}

// ============================================================================
// Hook Implementation
// ============================================================================

export function useFreezeOperations({
  tokenStatePda,
  currentAuthority,
  freezeAuthorityPda,
  network = 'localnet',
  onSuccess,
  onError,
}: UseFreezeOperationsProps): FreezeOperationsReturn {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);

  const { connection, publicKey, sendTransaction } = useWalletContext();

  const execute = useCallback(async (
    walletAddress: string,
    action: 'freeze' | 'unfreeze'
  ): Promise<FreezeResult> => {
    // Validate wallet address
    let walletPubkey: PublicKey;
    try {
      walletPubkey = new PublicKey(walletAddress);
    } catch {
      const errorMessage = 'Invalid wallet address';
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    }

    // Validate authority
    if (!currentAuthority) {
      const errorMessage = 'No current authority available';
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    }

    if (!publicKey) {
      const errorMessage = 'Wallet not connected';
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    }

    if (!connection || !sendTransaction) {
      const errorMessage = 'Wallet adapter not available';
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    }

    // Use dynamic program ID from configuration
    const programId = new PublicKey(PROGRAM_IDS[network]?.tokenManager || PROGRAM_IDS.localnet.tokenManager);

    setLoading(true);
    setError(null);
    setSignature(null);

    try {
      // Derive token mint and ATA
      const tokenStateAccount = await connection.getAccountInfo(tokenStatePda);
      if (!tokenStateAccount) {
        throw new Error('Token state account not found');
      }

      // Parse mint from token state (placeholder - depends on actual account layout)
      const mint = new PublicKey('So11111111111111111111111111111111111111112'); // Fallback

      // Get associated token account
      const tokenAccount = getAssociatedTokenAddressSync(mint, walletPubkey);

      // Check if account exists
      try {
        const accountInfo = await connection.getAccountInfo(tokenAccount);
        if (!accountInfo) {
          throw new Error('Token account not found');
        }

        // Check current frozen state for freeze action
        if (action === 'freeze') {
          const tokenAccountInfo = await getAccount(connection, tokenAccount);
          if (tokenAccountInfo.isFrozen) {
            throw new Error('Account is already frozen');
          }
        }

        // Check unfrozen state for unfreeze action
        if (action === 'unfreeze') {
          const tokenAccountInfo = await getAccount(connection, tokenAccount);
          if (!tokenAccountInfo.isFrozen) {
            throw new Error('Account is not frozen');
          }
        }
      } catch (err: any) {
        throw new Error(`Token account error: ${err.message}`);
      }

      // Build SPL Token-2022 freeze/unfreeze instruction
      // This uses the native SPL Token-2022 freeze state
      const { freezeAccount: freezeInstruction, unfreezeAccount: unfreezeInstruction } = 
        await import('@solana/spl-token');

      const instruction = action === 'freeze'
        ? freezeInstruction({
            connection,
            account: tokenAccount,
            freezeAuthority: freezeAuthorityPda,
          })
        : unfreezeInstruction({
            connection,
            account: tokenAccount,
            freezeAuthority: freezeAuthorityPda,
          });

      // Create and send transaction
      const tx = new Transaction().add(instruction);
      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = currentAuthority;

      const sig = await sendTransaction(tx, connection);

      setSignature(sig);
      onSuccess?.(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Transaction failed';
      setError(errorMessage);
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [tokenStatePda, currentAuthority, freezeAuthorityPda, onSuccess, onError, network, connection, sendTransaction]);

  const freezeAccount = useCallback(async (
    walletAddress: string
  ): Promise<FreezeResult> => {
    return execute(walletAddress, 'freeze');
  }, [execute]);

  const unfreezeAccount = useCallback(async (
    walletAddress: string
  ): Promise<FreezeResult> => {
    return execute(walletAddress, 'unfreeze');
  }, [execute]);

  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setSignature(null);
  }, []);

  return {
    freezeAccount,
    unfreezeAccount,
    loading,
    error,
    signature,
    reset,
  };
}

/**
 * Simple wallet context for hooks that need connection/signer
 * MIGRADO: Extracted from solana-rwa.ts legacy client
 */
function useWalletContext() {
  const { connection } = useConnection();
  const { publicKey, sendTransaction } = useWallet();
  
  return { connection, publicKey, sendTransaction };
}
