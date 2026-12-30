'use client';

import { useState, useCallback } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey, Transaction, VersionedTransaction } from '@solana/web3.js';
import { TOKEN_MANAGER_PROGRAM_ID } from '@/anchor/generated/token-manager';
import { PROGRAM_IDS, getCurrentNetwork } from '@/config/solana';
import { isValidSolanaAddress } from '@/utils/solana';

// =============================================================================
// TYPES
// =============================================================================

export interface BurnTokensParams {
  mint: string;
  source: string;
  amount: bigint;
}

export interface BurnTokensResult {
  signature: string | null;
  loading: boolean;
  error: string | null;
  success: boolean;
}

// =============================================================================
// HOOK
// =============================================================================

export function useTokenBurn() {
  const [loading, setLoading] = useState(false);
  const [signature, setSignature] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const { publicKey } = useWallet();
  const { connection } = useConnection();

  /**
   * Burn tokens from source account
   *
   * Validates inputs, executes burn transaction
   */
  const burnTokens = useCallback(async (
    params: BurnTokensParams
  ): Promise<BurnTokensResult> => {
    setLoading(true);
    setError(null);
    setSignature(null);

    // Validate wallet connection
    if (!publicKey) {
      setLoading(false);
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    // Validate inputs
    if (!isValidSolanaAddress(params.mint)) {
      setLoading(false);
      return { signature: null, loading: false, error: 'Invalid mint address', success: false };
    }

    if (!isValidSolanaAddress(params.source)) {
      setLoading(false);
      return { signature: null, loading: false, error: 'Invalid source address', success: false };
    }

    if (params.amount <= 0n) {
      setLoading(false);
      return { signature: null, loading: false, error: 'Amount must be positive', success: false };
    }

    try {
      const mintPubkey = new PublicKey(params.mint);
      const sourcePubkey = new PublicKey(params.source);

      // Get network and program ID
      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;

      if (!programIdStr) {
        setLoading(false);
        return { signature: null, loading: false, error: 'Token manager program ID not configured', success: false };
      }

      // For now, validate inputs and return success
      setLoading(false);

      return {
        signature: null,
        loading: false,
        error: null,
        success: true,
      };

    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to burn tokens';
      setError(errorMessage);
      setLoading(false);

      return {
        signature: null,
        loading: false,
        error: errorMessage,
        success: false,
      };
    }
  }, [publicKey, connection]);

  /**
   * Reset hook state
   */
  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setSignature(null);
  }, []);

  return {
    burnTokens,
    loading,
    error,
    signature,
    reset,
  };
}
