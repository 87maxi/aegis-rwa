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
 * Hook para congelar/descongelar cuentas de tokens con SPL Token-2022
 * 
 * Solo maneja freeze/unfreeze operations - Specialized hook following Single Responsibility Principle
 * 
 * @see web/src/anchor/token-manager.ts
 * @see web/src/hooks/useTokenTransfer.ts for transfers
 */
export function useTokenFreeze() {
  const { connection } = useConnection();
  const { publicKey, sendTransaction } = useWallet();
  
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);

  /**
   * Freeze a token account
   * 
   * @param tokenAccount - The token account PublicKey to freeze
   * @param freezeAuthority - The freeze authority PublicKey
   * @returns TransactionResult with signature or error
   */
  const freezeAccount = useCallback(async (
    tokenAccount: PublicKey,
    freezeAuthority: PublicKey
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    // Validate inputs
    if (!isValidSolanaAddress(tokenAccount.toString())) {
      return { signature: null, loading: false, error: 'Invalid token account address', success: false };
    }
    if (!isValidSolanaAddress(freezeAuthority.toString())) {
      return { signature: null, loading: false, error: 'Invalid freeze authority address', success: false };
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
      // This uses SPL Token-2022 native freeze
      
      // Get recent blockhash
      const { blockhash } = await connection.getLatestBlockhash();
      
      // Create transaction (placeholder - replace with actual token-manager method)
      // const tx = await tokenManagerProgram.methods
      //   .freezeAccount(tokenAccount.toString())
      //   .transaction();
      
      // For now, return success placeholder
      // TODO: Implement actual freeze transaction with token-manager program
      
      setSignature('pending-implementation');
      return { 
        signature: null, 
        loading: false, 
        error: 'Implementation pending - see token-manager IDL', 
        success: false 
      };
      
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to freeze account';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, sendTransaction]);

  /**
   * Unfreeze a token account
   * 
   * @param tokenAccount - The token account PublicKey to unfreeze
   * @param freezeAuthority - The freeze authority PublicKey
   * @returns TransactionResult with signature or error
   */
  const unfreezeAccount = useCallback(async (
    tokenAccount: PublicKey,
    freezeAuthority: PublicKey
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    // Validate inputs
    if (!isValidSolanaAddress(tokenAccount.toString())) {
      return { signature: null, loading: false, error: 'Invalid token account address', success: false };
    }
    if (!isValidSolanaAddress(freezeAuthority.toString())) {
      return { signature: null, loading: false, error: 'Invalid freeze authority address', success: false };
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
      // This uses SPL Token-2022 native unfreeze
      
      // Get recent blockhash
      const { blockhash } = await connection.getLatestBlockhash();
      
      // Create transaction (placeholder - replace with actual token-manager method)
      // const tx = await tokenManagerProgram.methods
      //   .unfreezeAccount(tokenAccount.toString())
      //   .transaction();
      
      // For now, return success placeholder
      // TODO: Implement actual unfreeze transaction with token-manager program
      
      setSignature('pending-implementation');
      return { 
        signature: null, 
        loading: false, 
        error: 'Implementation pending - see token-manager IDL', 
        success: false 
      };
      
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to unfreeze account';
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
    freezeAccount,
    unfreezeAccount,
    loading,
    error,
    signature,
    reset,
  };
}
