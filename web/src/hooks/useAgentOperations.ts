/**
 * useAgentOperations.ts
 * 
 * Hook para manejar operaciones de agentes (add/remove agent).
 * Los agentes pueden realizar operaciones de mint/burn/transfer en nombre del emisor.
 *
 * MIGRADO: De solana-rwa.ts legacy a token-manager program
 */

'use client';

import React, { useCallback, useState } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey, Transaction } from '@solana/web3.js';
import {
  deriveAgentPda,
} from '@/anchor/pdas';
import { PROGRAM_IDS } from '@/config/solana';

// ============================================================================
// Types
// ============================================================================

export interface AgentResult {
  signature: string | null;
  loading: boolean;
  error: string | null;
  success: boolean;
}

export interface UseAgentOperationsProps {
  tokenStatePda: PublicKey;
  currentAuthority: PublicKey;
  network?: 'localnet' | 'devnet' | 'mainnet';
  onSuccess?: (signature: string) => void;
  onError?: (error: string) => void;
}

export interface AgentOperationsReturn {
  addAgent: (agentAddress: string) => Promise<AgentResult>;
  removeAgent: (agentAddress: string) => Promise<AgentResult>;
  loading: boolean;
  error: string | null;
  signature: string | null;
  reset: () => void;
}

// ============================================================================
// Hook Implementation
// ============================================================================

export function useAgentOperations({
  tokenStatePda,
  currentAuthority,
  network = 'localnet',
  onSuccess,
  onError,
}: UseAgentOperationsProps): AgentOperationsReturn {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);

  const { connection, publicKey, sendTransaction } = useWalletContext();

  const execute = useCallback(async (
    agentAddress: string,
    action: 'add' | 'remove'
  ): Promise<AgentResult> => {
    // Validate agent address
    let agentPubkey: PublicKey;
    try {
      agentPubkey = new PublicKey(agentAddress);
    } catch {
      const errorMessage = 'Invalid agent address';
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

    // Validate that agent is not the same as authority
    if (agentAddress.toLowerCase() === currentAuthority.toBase58().toLowerCase()) {
      const errorMessage = 'Agent cannot be the same as the current authority';
      onError?.(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    }

    // Use dynamic program ID from configuration
    const programId = new PublicKey(PROGRAM_IDS[network]?.tokenManager || PROGRAM_IDS.localnet.tokenManager);
    
    setLoading(true);
    setError(null);
    setSignature(null);

    try {
      // Derive agent account PDA
      const agentPda = deriveAgentPda(tokenStatePda, agentPubkey, programId);

      // Build transaction based on action
      // Note: Actual implementation depends on token-manager IDL
      // Placeholder for add/remove agent instruction
      
      const tx = new Transaction();
      
      // TODO: Add agent instruction from token-manager IDL
      // For add agent:
      // tx.add(agentManagerProgram.methods.addAgent(agentPubkey.toBase58()).instruction());
      // For remove agent:
      // tx.add(agentManagerProgram.methods.removeAgent(agentPubkey.toBase58()).instruction());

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
  }, [tokenStatePda, currentAuthority, onSuccess, onError, network, connection, sendTransaction]);

  const addAgent = useCallback(async (
    agentAddress: string
  ): Promise<AgentResult> => {
    return execute(agentAddress, 'add');
  }, [execute]);

  const removeAgent = useCallback(async (
    agentAddress: string
  ): Promise<AgentResult> => {
    return execute(agentAddress, 'remove');
  }, [execute]);

  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setSignature(null);
  }, []);

  return {
    addAgent,
    removeAgent,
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
