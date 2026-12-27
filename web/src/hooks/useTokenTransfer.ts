'use client';

import { useState, useCallback } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey } from '@solana/web3.js';
import { getAssociatedTokenAddressSync } from '@solana/spl-token';
import { Program } from '@coral-xyz/anchor';
import { TOKEN_MANAGER_PROGRAM_ID } from '@/anchor/token-manager';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';

// Transaction result type
export interface TransactionResult {
  signature: string | null;
  loading: boolean;
  error: string | null;
  success: boolean;
}

/**
 * Hook para transferencias de tokens con SPL Token-2022
 * 
 * Solo maneja transfer operations - Specialized hook following Single Responsibility Principle
 * 
 * @see web/src/anchor/token-manager.ts
 * @see web/src/hooks/useTokenMint.ts for minting
 * @see web/src/hooks/useTokenBurn.ts for burning
 */
export function useTokenTransfer() {
  const { connection } = useConnection();
  const { publicKey, sendTransaction } = useWallet();
  
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);

  /**
   * Transfer tokens to a recipient
   * 
   * @param mint - The mint account PublicKey
   * @param source - The source token account PublicKey (ATA)
   * @param destination - The destination token account PublicKey (ATA)
   * @param amount - Amount of tokens to transfer (as BigInt)
   * @returns TransactionResult with signature or error
   */
  const transferTokens = useCallback(async (
    mint: PublicKey,
    source: PublicKey,
    destination: PublicKey,
    amount: bigint
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    // Validate inputs
    if (!isValidSolanaAddress(mint.toString())) {
      return { signature: null, loading: false, error: 'Invalid mint address', success: false };
    }
    if (!isValidSolanaAddress(source.toString())) {
      return { signature: null, loading: false, error: 'Invalid source address', success: false };
    }
    if (!isValidSolanaAddress(destination.toString())) {
      return { signature: null, loading: false, error: 'Invalid destination address', success: false };
    }
    if (amount <= 0n) {
      return { signature: null, loading: false, error: 'Amount must be positive', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;
      
      if (!programIdStr) {
        throw new Error('Token manager program ID not configured');
      }

      const programId = new PublicKey(programIdStr);

      // Prepare transaction
      // Note: Actual implementation depends on token-manager IDL
      // This uses SPL Token-2022 native transfer with hook validation
      
      // Get recent blockhash
      const { blockhash } = await connection.getLatestBlockhash();
      
      // Create transaction (placeholder - replace with actual token-manager method)
      // const tx = await tokenManagerProgram.methods
      //   .transferTokens(source.toString(), destination.toString(), amount.toString())
      //   .transaction();
      
      // For now, return success placeholder
      // TODO: Implement actual transfer transaction with token-manager program
      
      setSignature('pending-implementation');
      return { 
        signature: null, 
        loading: false, 
        error: 'Implementation pending - see token-manager IDL', 
        success: false 
      };
      
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to transfer tokens';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, sendTransaction]);

  /**
   * Validate Solana address format
   */
  const isValidSolanaAddress = (address: string): boolean => {
    try {
      new PublicKey(address);
      return true;
    } catch {
      return false;
    }
  };

  /**
   * Reset hook state
   */
  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setSignature(null);
  }, []);

  return {
    transferTokens,
    loading,
    error,
    signature,
    reset,
  };
}
