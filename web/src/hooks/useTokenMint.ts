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
 * Hook para operaciones de mint de tokens con SPL Token-2022
 * 
 * Solo maneja mint operations - Specialized hook following Single Responsibility Principle
 * 
 * @see web/src/anchor/token-manager.ts
 * @see web/src/hooks/useTokenBurn.ts for burning tokens
 * @see web/src/hooks/useTokenTransfer.ts for transfers
 */
export function useTokenMint() {
  const { connection } = useConnection();
  const { publicKey, sendTransaction } = useWallet();
  
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);

  /**
   * Mint tokens to a destination account
   * 
   * @param mint - The mint account PublicKey
   * @param destination - The destination account PublicKey (ATA)
   * @param amount - Amount of tokens to mint (as BigInt)
   * @returns TransactionResult with signature or error
   */
  const mintTokens = useCallback(async (
    mint: PublicKey,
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
      // This is a placeholder - replace with actual method call
      
      // Get recent blockhash
      const { blockhash } = await connection.getLatestBlockhash();
      
      // Create transaction (placeholder - replace with actual token-manager method)
      // const tx = await tokenManagerProgram.methods
      //   .mintTokens(mint.toString(), destination.toString(), amount.toString())
      //   .transaction();
      
      // For now, return success placeholder
      // TODO: Implement actual mint transaction with token-manager program
      
      setSignature('pending-implementation');
      return { 
        signature: null, 
        loading: false, 
        error: 'Implementation pending - see token-manager IDL', 
        success: false 
      };
      
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to mint tokens';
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
    mintTokens,
    loading,
    error,
    signature,
    reset,
  };
}
