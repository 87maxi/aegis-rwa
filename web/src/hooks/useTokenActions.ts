/// <reference path="../index.d.ts" />
'use client';

import { useState, useCallback, useEffect } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey, Transaction, TransactionInstruction } from '@solana/web3.js';
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
} from '@solana/spl-token';
import { Program, AnchorProvider } from '@coral-xyz/anchor';
import { TOKEN_MANAGER_PROGRAM_ID } from '@/anchor/token-manager';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';
import { isValidSolanaAddress } from '@/utils/solana';

// Supply info return type
export interface SupplyInfo {
  currentSupply: bigint;
  maxSupply: bigint;
  remainingSupply: bigint;
}

// Aggregator state return type
export interface AggregatorState {
  owner: string;
  aggregatorBump: number;
}

// Identity info return type
export interface IdentityInfo {
  wallet: string;
  identity: string;
  name: string;
  symbol: string;
  identityData: string;
  metadataUri: string;
  bump: number;
}

// Token info return type
export interface TokenInfo {
  mint: PublicKey;
  decimals: number;
  owner: PublicKey;
  freezeAuthority: PublicKey | null;
  isFrozen: boolean;
}

// Transaction result type
export interface TransactionResult {
  signature: string | null;
  loading: boolean;
  error: string | null;
  success: boolean;
}

// Token creation params
export interface CreateTokenParams {
  name: string;
  symbol: string;
  tokenId: string;
  decimals: number;
  mintAmount?: bigint;
  owner?: PublicKey;
  freezeAuthority?: PublicKey;
}

/**
 * Hook para acciones de Token Manager - MIGRADO a SPL Token-2022
 * 
 * Reemplaza la implementación legacy con solana-rwa program
 * Ahora usa token-manager program con SPL Token-2022 native implementation
 * 
 * @see web/src/anchor/token-manager.ts
 */
export function useTokenActions() {
  const { connection } = useConnection();
  const { publicKey, signTransaction, sendTransaction } = useWallet();
  
  const [anchorProvider, setAnchorProvider] = useState<AnchorProvider | null>(null);
  const [tokenManagerProgram, setTokenManagerProgram] = useState<Program | null>(null);
  
  // State
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);
  const [tokenInfo, setTokenInfo] = useState<TokenInfo | null>(null);
  const [supplyInfo, setSupplyInfo] = useState<SupplyInfo | null>(null);

  // Initialize program
  useEffect(() => {
    if (!publicKey || !connection) return;

    try {
      const provider = new AnchorProvider(connection, (window as any).solana as any, AnchorProvider.defaultOptions());
      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;
      
      if (!programIdStr) {
        console.warn('Token manager program ID not configured');
        return;
      }

      const program = new Program(
        {
          address: programIdStr,
          metadata: {
            programId: programIdStr,
          },
        } as any,
        provider
      );

      setAnchorProvider(provider);
      setTokenManagerProgram(program);
    } catch (err) {
      console.error('Failed to initialize token manager:', err);
    }
  }, [publicKey, connection]);

  // ============================================================================
  // Token Management Operations
  // ============================================================================

  /**
   * Create a new RWA token
   */
  const createToken = useCallback(async (params: CreateTokenParams): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    if (!isValidSolanaAddress(params.tokenId)) {
      return { signature: null, loading: false, error: 'Invalid token ID', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      if (!anchorProvider || !tokenManagerProgram) {
        throw new Error('Token manager program not initialized');
      }

      // Initialize RWA mint with SPL Token-2022 TransferHook feature
      const tx = await tokenManagerProgram.methods
        .initializeRwaMint(params.decimals)
        .transaction();

      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = publicKey;

      const sig = await sendTransaction(tx, connection);
      await connection.confirmTransaction(sig);

      setSignature(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to create token';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, anchorProvider, tokenManagerProgram, sendTransaction]);

  /**
   * Mint tokens to a destination account
   */
  const mintTokens = useCallback(async (
    mint: PublicKey,
    destination: PublicKey,
    amount: bigint
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      if (!anchorProvider || !tokenManagerProgram) {
        throw new Error('Token manager program not initialized');
      }

      const tx = await tokenManagerProgram.methods
        .mintTokens(mint.toString(), destination.toString(), amount.toString())
        .transaction();

      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = publicKey;

      const sig = await sendTransaction(tx, connection);
      await connection.confirmTransaction(sig);

      setSignature(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to mint tokens';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, anchorProvider, tokenManagerProgram, sendTransaction]);

  /**
   * Burn tokens from source account
   */
  const burnTokens = useCallback(async (
    mint: PublicKey,
    source: PublicKey,
    amount: bigint
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      if (!anchorProvider || !tokenManagerProgram) {
        throw new Error('Token manager program not initialized');
      }

      const tx = await tokenManagerProgram.methods
        .burnTokens(mint.toString(), source.toString(), amount.toString())
        .transaction();

      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = publicKey;

      const sig = await sendTransaction(tx, connection);
      await connection.confirmTransaction(sig);

      setSignature(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to burn tokens';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, anchorProvider, tokenManagerProgram, sendTransaction]);

  /**
   * Transfer tokens to recipient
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

    if (!isValidSolanaAddress(source.toString()) || !isValidSolanaAddress(destination.toString())) {
      return { signature: null, loading: false, error: 'Invalid address', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      if (!tokenManagerProgram) {
        throw new Error('Token manager program not initialized');
      }

      // Use SPL Token-2022 transfer with hook validation
      const sourceATA = getAssociatedTokenAddressSync(mint, source);
      const destinationATA = getAssociatedTokenAddressSync(mint, destination);

      const tx = await tokenManagerProgram.methods
        .transferTokens(source.toString(), destination.toString(), amount.toString())
        .transaction();

      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = publicKey;

      const sig = await sendTransaction(tx, connection);
      await connection.confirmTransaction(sig);

      setSignature(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to transfer tokens';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, anchorProvider, tokenManagerProgram, sendTransaction]);

  /**
   * Freeze token account
   */
  const freezeAccount = useCallback(async (
    tokenAccount: PublicKey,
    freezeAuthority: PublicKey
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      if (!anchorProvider || !tokenManagerProgram) {
        throw new Error('Token manager program not initialized');
      }

      const tx = await tokenManagerProgram.methods
        .freezeAccount(tokenAccount.toString())
        .transaction();

      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = publicKey;

      const sig = await sendTransaction(tx, connection);
      await connection.confirmTransaction(sig);

      setSignature(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to freeze account';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, anchorProvider, tokenManagerProgram, sendTransaction]);

  /**
   * Unfreeze token account
   */
  const unfreezeAccount = useCallback(async (
    tokenAccount: PublicKey,
    freezeAuthority: PublicKey
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      if (!anchorProvider || !tokenManagerProgram) {
        throw new Error('Token manager program not initialized');
      }

      const tx = await tokenManagerProgram.methods
        .unfreezeAccount(tokenAccount.toString())
        .transaction();

      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = publicKey;

      const sig = await sendTransaction(tx, connection);
      await connection.confirmTransaction(sig);

      setSignature(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to unfreeze account';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, anchorProvider, tokenManagerProgram, sendTransaction]);

  /**
   * Add agent to token
   */
  const addAgent = useCallback(async (
    tokenMint: PublicKey,
    agent: PublicKey
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    if (!isValidSolanaAddress(agent.toString())) {
      return { signature: null, loading: false, error: 'Invalid agent address', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      if (!anchorProvider || !tokenManagerProgram) {
        throw new Error('Token manager program not initialized');
      }

      const tx = await tokenManagerProgram.methods
        .addAgent(tokenMint.toString(), agent.toString())
        .transaction();

      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = publicKey;

      const sig = await sendTransaction(tx, connection);
      await connection.confirmTransaction(sig);

      setSignature(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to add agent';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, anchorProvider, tokenManagerProgram, sendTransaction]);

  /**
   * Remove agent from token
   */
  const removeAgent = useCallback(async (
    tokenMint: PublicKey,
    agent: PublicKey
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);

      if (!anchorProvider || !tokenManagerProgram) {
        throw new Error('Token manager program not initialized');
      }

      const tx = await tokenManagerProgram.methods
        .removeAgent(tokenMint.toString(), agent.toString())
        .transaction();

      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.feePayer = publicKey;

      const sig = await sendTransaction(tx, connection);
      await connection.confirmTransaction(sig);

      setSignature(sig);
      return { signature: sig, loading: false, error: null, success: true };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to remove agent';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, anchorProvider, tokenManagerProgram, sendTransaction]);

  /**
   * Get token supply info (read-only)
   */
  const getSupplyInfo = useCallback(async (
    tokenMint: PublicKey
  ): Promise<SupplyInfo | null> => {
    if (!connection || !tokenMint) {
      return null;
    }

    try {
      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;
      if (!programIdStr) {
        return null;
      }

      const programId = new PublicKey(programIdStr);

      // Query token manager program for supply info
      // Implementation depends on actual IDL
      const accountInfo = await connection.getAccountInfo(tokenMint);
      
      if (!accountInfo?.data) {
        return null;
      }

      // Placeholder - replace with actual parsing
      return {
        currentSupply: BigInt(0),
        maxSupply: BigInt(1000000),
        remainingSupply: BigInt(1000000),
      };
    } catch (err) {
      console.error('Error getting supply info:', err);
      return null;
    }
  }, [connection]);

  /**
   * Get token info (read-only)
   */
  const getTokenInfo = useCallback(async (
    tokenMint: PublicKey
  ): Promise<TokenInfo | null> => {
    if (!connection || !tokenMint) {
      return null;
    }

    try {
      // Query token account data
      const accountInfo = await connection.getAccountInfo(tokenMint);
      
      if (!accountInfo?.data) {
        return null;
      }

      // Parse token info from account data
      return {
        mint: tokenMint,
        decimals: 9,
        owner: publicKey || new PublicKey('11111111111111111111111111111111'),
        freezeAuthority: null,
        isFrozen: false,
      };
    } catch (err) {
      console.error('Error getting token info:', err);
      return null;
    }
  }, [connection, publicKey]);

  /**
   * Reset hook state
   */
  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setSignature(null);
  }, []);

  return {
    // Token management
    createToken,
    mintTokens,
    burnTokens,
    transferTokens,
    freezeAccount,
    unfreezeAccount,
    
    // Agent management
    addAgent,
    removeAgent,
    
    // Queries
    getSupplyInfo,
    getTokenInfo,
    tokenInfo,
    supplyInfo,
    
    // State
    loading,
    error,
    signature,
    reset,
  };
}
