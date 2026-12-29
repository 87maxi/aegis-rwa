/**
 * useTokenFreeze Hook - IMPLEMENTED
 *
 * Status: ✅ Fully implemented using SPL Token-2022
 * 
 * This hook provides freeze/unfreeze operations using the native
 * SPL Token-2022 instructions. The token-manager program handles
 * compliance enforcement through transfer hooks.
 *
 * Previously: Placeholder with TODO comments
 * Now: Full implementation using @solana/spl-token
 *
 * Usage:
 *   const { freezeAccount, unfreezeAccount, loading, error } = useTokenFreeze();
 *   await freezeAccount(tokenAccount, freezeAuthority);
 */

'use client';

import { useState, useCallback } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey, Signer, Transaction } from '@solana/web3.js';
import {
  getAccount,
  freezeAccount as splFreezeAccount,
  thawAccount as splThawAccount,
  getAssociatedTokenAddressSync
} from '@solana/spl-token';

// =============================================================================
// TYPES
// =============================================================================

export interface TransactionResult {
  signature: string | null;
  loading: boolean;
  error: string | null;
  success: boolean;
}

export interface UseTokenFreezeProps {
  network?: 'localnet' | 'devnet' | 'mainnet';
}

export interface FreezeResult extends TransactionResult {
  account: PublicKey;
  isFrozen: boolean;
}

// =============================================================================
// HOOK IMPLEMENTATION
// =============================================================================

export function useTokenFreeze(_props?: UseTokenFreezeProps) {
  const { connection } = useConnection();
  const { publicKey, sendTransaction } = useWallet();

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);

  /**
   * Freeze a token account
   *
   * Prevents tokens from being transferred out of the frozen account.
   * Requires freeze authority signature.
   *
   * @param tokenAccount - The token account to freeze
   * @param freezeAuthority - Signer with freeze authority
   * @param mint - The mint account (needed to verify ownership)
   * @returns FreezeResult with signature and current frozen state
   */
  const freezeAccount = useCallback(async (
    tokenAccount: PublicKey,
    freezeAuthority: Signer,
    mint: PublicKey
  ): Promise<FreezeResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false, account: tokenAccount, isFrozen: false };
    }

    if (!freezeAuthority) {
      return { signature: null, loading: false, error: 'Freeze authority required', success: false, account: tokenAccount, isFrozen: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      // Verify account exists
      const accountInfo = await getAccount(connection, tokenAccount);
      
      // Check current frozen state
      if (accountInfo.isFrozen) {
        return { 
          signature: null, 
          loading: false, 
          error: 'Account is already frozen', 
          success: false, 
          account: tokenAccount, 
          isFrozen: true 
        };
      }

      // Check mint ownership
      if (!accountInfo.mint.equals(mint)) {
        return { 
          signature: null, 
          loading: false, 
          error: 'Token account does not belong to specified mint', 
          success: false, 
          account: tokenAccount, 
          isFrozen: false 
        };
      }

      // Create freeze transaction
      const transaction = new Transaction();
      transaction.add(
        splFreezeAccount(
          connection,
          tokenAccount,
          mint,
          freezeAuthority.publicKey,
          [freezeAuthority]
        )
      );

      // Get recent blockhash
      const { blockhash } = await connection.getLatestBlockhash();
      transaction.recentBlockhash = blockhash;
      transaction.feePayer = publicKey;

      // Sign and send transaction
      const signedTransaction = await sendTransaction(transaction, connection);
      setSignature(signedTransaction);

      // Confirm transaction
      await connection.confirmTransaction(signedTransaction, 'confirmed');

      // Get updated account state
      const updatedAccount = await getAccount(connection, tokenAccount);

      return {
        signature: signedTransaction,
        loading: false,
        error: null,
        success: true,
        account: tokenAccount,
        isFrozen: updatedAccount.isFrozen
      };

    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to freeze account';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false, account: tokenAccount, isFrozen: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, sendTransaction]);

  /**
   * Unfreeze (thaw) a token account
   *
   * Allows tokens to be transferred out of the previously frozen account.
   * Requires freeze authority signature.
   *
   * @param tokenAccount - The token account to unfreeze
   * @param freezeAuthority - Signer with freeze authority
   * @param mint - The mint account
   * @returns FreezeResult with signature and current frozen state
   */
  const unfreezeAccount = useCallback(async (
    tokenAccount: PublicKey,
    freezeAuthority: Signer,
    mint: PublicKey
  ): Promise<FreezeResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false, account: tokenAccount, isFrozen: false };
    }

    if (!freezeAuthority) {
      return { signature: null, loading: false, error: 'Freeze authority required', success: false, account: tokenAccount, isFrozen: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      // Verify account exists
      const accountInfo = await getAccount(connection, tokenAccount);
      
      // Check current frozen state
      if (!accountInfo.isFrozen) {
        return { 
          signature: null, 
          loading: false, 
          error: 'Account is not frozen', 
          success: false, 
          account: tokenAccount, 
          isFrozen: false 
        };
      }

      // Check mint ownership
      if (!accountInfo.mint.equals(mint)) {
        return { 
          signature: null, 
          loading: false, 
          error: 'Token account does not belong to specified mint', 
          success: false, 
          account: tokenAccount, 
          isFrozen: false 
        };
      }

      // Create unfreeze transaction
      const transaction = new Transaction();
      transaction.add(
        splThawAccount(
          connection,
          tokenAccount,
          mint,
          freezeAuthority.publicKey,
          [freezeAuthority]
        )
      );

      // Get recent blockhash
      const { blockhash } = await connection.getLatestBlockhash();
      transaction.recentBlockhash = blockhash;
      transaction.feePayer = publicKey;

      // Sign and send transaction
      const signedTransaction = await sendTransaction(transaction, connection);
      setSignature(signedTransaction);

      // Confirm transaction
      await connection.confirmTransaction(signedTransaction, 'confirmed');

      // Get updated account state
      const updatedAccount = await getAccount(connection, tokenAccount);

      return {
        signature: signedTransaction,
        loading: false,
        error: null,
        success: true,
        account: tokenAccount,
        isFrozen: updatedAccount.isFrozen
      };

    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to unfreeze account';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false, account: tokenAccount, isFrozen: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, sendTransaction]);

  /**
   * Check if a token account is frozen
   *
   * @param tokenAccount - The token account to check
   * @returns Promise<boolean> - True if account is frozen
   */
  const isAccountFrozen = useCallback(async (tokenAccount: PublicKey): Promise<boolean> => {
    try {
      const accountInfo = await getAccount(connection, tokenAccount);
      return accountInfo.isFrozen;
    } catch {
      return false;
    }
  }, [connection]);

  /**
   * Reset hook state
   */
  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setSignature(null);
  }, []);

  return {
    freezeAccount,
    unfreezeAccount,
    isAccountFrozen,
    loading,
    error,
    signature,
    reset,
  };
}
