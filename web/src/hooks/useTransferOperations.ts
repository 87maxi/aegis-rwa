'use client';

import { useState, useCallback, useRef, useEffect } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey } from '@solana/web3.js';
import { isValidSolanaAddress } from '@/utils/solana';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';

/**
 * useTransferOperations.ts - DEPRECATED
 *
 * ⚠️ DEPRECATED: This hook uses legacy instruction builders that have been removed.
 * 
 * MIGRATION GUIDE:
 * - transferTokens: Use @solana/spl-token native transfer or useTokenTransfer hook
 * - mintTokens: Use useTokenMint hook
 * - burnTokens: Use useTokenBurn hook
 * 
 * @deprecated Use specialized hooks: useTokenTransfer, useTokenMint, useTokenBurn
 */

export interface TransactionResult {
  signature: string | null;
  loading: boolean;
  error: string | null;
  success: boolean;
}

export interface UseTransferOperationsProps {
  tokenStatePda: string | null;
  onSuccess?: (signature: string) => void;
  onError?: (error: string) => void;
}

/**
 * Hook para operaciones de transferencia - DEPRECATED
 * 
 * ⚠️ This hook is deprecated and will throw errors when used.
 * Migrate to: useTokenTransfer, useTokenMint, useTokenBurn hooks
 */
export function useTransferOperations({
  tokenStatePda,
  onSuccess,
  onError,
}: UseTransferOperationsProps) {
  const { connection } = useConnection();
  const { publicKey, signTransaction } = useWallet();

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);

  // Refs to stabilize callbacks
  const signTransactionRef = useRef(signTransaction);
  const publicKeyRef = useRef(publicKey);

  useEffect(() => { signTransactionRef.current = signTransaction; }, [signTransaction]);
  useEffect(() => { publicKeyRef.current = publicKey; }, [publicKey]);

  const reset = useCallback(() => {
    setError(null);
    setSignature(null);
  }, []);

  const getProgramId = useCallback(() => {
    const network = getCurrentNetwork();
    const programIdStr = PROGRAM_IDS[network]?.tokenManager;
    if (!programIdStr) {
      throw new Error('Solana RWA program ID not configured');
    }
    return new PublicKey(programIdStr);
  }, []);

  const transferTokens = useCallback(async (
    recipient: string,
    amount: number
  ): Promise<TransactionResult> => {
    const currentPublicKey = publicKeyRef.current;

    if (!currentPublicKey || !tokenStatePda) {
      const errorMsg = 'Wallet not connected or token not selected';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    if (!isValidSolanaAddress(recipient)) {
      const errorMsg = 'Invalid recipient address';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    if (amount <= 0) {
      const errorMsg = 'Amount must be greater than zero';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    setLoading(true);
    setError(null);
    setSignature(null);

    try {
      // DEPRECATED: Instruction builders have been removed
      // Migrate to @solana/spl-token native transfer or useTokenTransfer hook
      throw new Error(
        'useTransferOperations is deprecated. ' +
        'Migrate to @solana/spl-token native instructions or use specialized hooks.'
      );

    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Transaction failed';
      setError(errorMessage);
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [tokenStatePda, getProgramId, onSuccess, onError]);

  const mintTokens = useCallback(async (
    recipient: string,
    amount: number
  ): Promise<TransactionResult> => {
    const currentPublicKey = publicKeyRef.current;

    if (!currentPublicKey || !tokenStatePda) {
      const errorMsg = 'Wallet not connected or token not selected';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    if (!isValidSolanaAddress(recipient)) {
      const errorMsg = 'Invalid recipient address';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    if (amount <= 0) {
      const errorMsg = 'Amount must be greater than zero';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    setLoading(true);
    setError(null);
    setSignature(null);

    try {
      // DEPRECATED: Instruction builders have been removed
      // Migrate to useTokenMint hook
      throw new Error(
        'useTransferOperations is deprecated. ' +
        'Migrate to @solana/spl-token native instructions or use specialized hooks.'
      );

    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Transaction failed';
      setError(errorMessage);
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [tokenStatePda, getProgramId, onSuccess, onError]);

  const burnTokens = useCallback(async (
    fromAddress: string,
    amount: number
  ): Promise<TransactionResult> => {
    const currentPublicKey = publicKeyRef.current;

    if (!currentPublicKey || !tokenStatePda) {
      const errorMsg = 'Wallet not connected or token not selected';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    if (!isValidSolanaAddress(fromAddress)) {
      const errorMsg = 'Invalid from address';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    if (amount <= 0) {
      const errorMsg = 'Amount must be greater than zero';
      setError(errorMsg);
      onError?.(errorMsg);
      return { signature: null, loading: false, error: errorMsg, success: false };
    }

    setLoading(true);
    setError(null);
    setSignature(null);

    try {
      // DEPRECATED: Instruction builders have been removed
      // Migrate to useTokenBurn hook
      throw new Error(
        'useTransferOperations is deprecated. ' +
        'Migrate to @solana/spl-token native instructions or use specialized hooks.'
      );

    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Transaction failed';
      setError(errorMessage);
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [tokenStatePda, getProgramId, onSuccess, onError]);

  return {
    transferTokens,
    mintTokens,
    burnTokens,
    loading,
    error,
    signature,
    reset,
  };
}
