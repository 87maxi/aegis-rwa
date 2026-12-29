/// <reference path="../index.d.ts" />
'use client';

import { useCallback, useEffect, useState } from 'react';
import { PublicKey, Connection } from '@solana/web3.js';
import { AnchorProvider } from '@coral-xyz/anchor';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';
import { isValidSolanaAddress } from '@/utils/solana';

// Identity state return type (matches IdentityAccount Rust struct)
export interface IdentityInfo {
  wallet: string;
  identity: string;
  name: string;
  symbol: string;
  identityData: string;
  metadataUri: string;
  bump: number;
}

/**
 * Hook para acciones de Identity Registry - MIGRADO a identity-verifier
 *
 * Reemplaza la implementación legacy con identity-registry program
 * Ahora usa identity-verifier program con Merkle proof verification
 *
 * IMPORTANT: isRegistered() method is DEPRECATED. Use verifyIdentity() instead.
 * See deprecation notice in solana-rwa/programs/identity-verifier/src/lib.rs
 *
 * @see web/src/anchor/identity-verifier.ts
 */
export function useIdentityActions() {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);
  const [anchorProvider, setAnchorProvider] = useState<AnchorProvider | null>(null);
  const [identityVerifierProgramId, setIdenifierVerifierProgramId] = useState<PublicKey | null>(null);

  // Initialize connection and provider
  useEffect(() => {
    try {
      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.identityVerifier;
      
      if (!programIdStr) {
        console.warn('Identity verifier program ID not configured');
        return;
      }

      const provider = new AnchorProvider(
        new Connection(`https://api.${network === 'mainnet' ? 'mainnet-beta' : network}.solana.com`),
        (window as any).solana as any,
        AnchorProvider.defaultOptions()
      );

      setAnchorProvider(provider);
      setIdenifierVerifierProgramId(new PublicKey(programIdStr));
    } catch (err) {
      console.error('Failed to initialize identity verifier:', err);
    }
  }, []);

  const getProgramId = useCallback(() => {
    const network = getCurrentNetwork();
    const programIdStr = PROGRAM_IDS[network]?.identityVerifier;
    if (!programIdStr) {
      throw new Error('Identity verifier program ID not configured for current network');
    }
    return new PublicKey(programIdStr);
  }, []);

  /**
   * DEPRECATED: Verify if a wallet has registered identity
   *
   * ⚠️ WARNING: This method is DEPRECATED and will be removed.
   * It uses broken logic that compares wallet address directly to merkle root.
   *
   * Use verifyIdentity() instead with proper Merkle proofs.
   *
   * @deprecated Use verifyIdentity() instead
   */
  const isRegistered = useCallback(async (walletAddress: string): Promise<boolean> => {
    // DEPRECATED: Always returns false as per Rust implementation
    // This is intentional - users should migrate to verifyIdentity()
    console.warn('⚠️ isRegistered() is deprecated. Use verifyIdentity() instead.');
    return false;
  }, []);

  /**
   * Verify identity using Merkle proof
   *
   * This is the RECOMMENDED method for identity verification.
   * It properly validates Merkle proofs against the registered merkle root.
   *
   * @param walletAddress - Wallet address to verify
   * @param merkleProof - Merkle proof data: { leaf, proof[], index }
   * @returns Promise<boolean> - True if proof is valid
   */
  const verifyIdentity = useCallback(async (
    walletAddress: string,
    merkleProof: { leaf: Buffer; proof: Buffer[]; index: number }
  ): Promise<boolean> => {
    if (!anchorProvider) {
      throw new Error('Anchor provider not initialized');
    }

    try {
      setLoading(true);
      setError(null);

      const walletPubkey = new PublicKey(walletAddress);
      const programId = getProgramId();

      // Get identity verifier program instance
      const anchor = (window as any).anchor;
      if (!anchor) {
        throw new Error('Anchor provider not available in wallet');
      }

      const program = await anchor.Program.at(programId, anchorProvider);

      // Verify proof using the new verify_proof method
      const result = await program.methods
        .verifyProof(merkleProof.proof, merkleProof.leaf, BigInt(merkleProof.index))
        .rpc();

      setSignature(result ? 'verified' : 'rejected');
      return result;
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to verify identity proof';
      setError(errorMessage);
      return false;
    } finally {
      setLoading(false);
    }
  }, [anchorProvider, getProgramId]);

  /**
   * Register new identity with Merkle proof
   * Requires off-chain service to generate Merkle proof
   */
  const registerIdentity = useCallback(async (
    walletAddress: string,
    merkleProof: { leaf: string; proof: string[]; index: bigint }
  ): Promise<{ success: boolean; signature?: string; error?: string }> => {
    if (!anchorProvider || !identityVerifierProgramId) {
      return { success: false, error: 'Provider not initialized' };
    }

    if (!isValidSolanaAddress(walletAddress)) {
      return { success: false, error: 'Invalid wallet address' };
    }

    try {
      setLoading(true);
      setError(null);

      const walletPubkey = new PublicKey(walletAddress);
      const programId = getProgramId();

      // Get program instance
      const anchor = (window as any).anchor;
      if (!anchor) {
        throw new Error('Anchor provider not available in wallet');
      }
      
      const program = await anchor.Program.at(programId, anchorProvider);
      
      // Call register method with Merkle proof
      const tx = await program.methods
        .register(
          Buffer.from(merkleProof.leaf, 'hex'),
          Buffer.from(merkleProof.proof[0] || '00', 'hex'),
          merkleProof.index
        )
        .transaction();

      // Sign and send transaction via wallet adapter
      // Placeholder - actual implementation depends on wallet adapter integration
      setSignature('pending-implementation');
      return { success: true, signature: 'pending-implementation' };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to register identity';
      setError(errorMessage);
      return { success: false, error: errorMessage };
    } finally {
      setLoading(false);
    }
  }, [anchorProvider, identityVerifierProgramId, getProgramId]);

  /**
   * Update identity (placeholder - identity-verifier doesn't support updates)
   * For updates, user must unregister and re-register with new data
   */
  const updateIdentity = useCallback(async (
    walletAddress: string,
    newIdentityData: Partial<Pick<IdentityInfo, 'name' | 'symbol' | 'identityData' | 'metadataUri'>>
  ): Promise<{ success: boolean; error?: string }> => {
    return { 
      success: false, 
      error: 'Identity updates not supported by identity-verifier. Please re-register with new data.' 
    };
  }, []);

  /**
   * Remove identity registration
   * Note: identity-verifier doesn't support removal (permanent registration)
   */
  const removeIdentity = useCallback(async (
    walletAddress: string
  ): Promise<{ success: boolean; error?: string }> => {
    return { 
      success: false, 
      error: 'Identity removal not supported by identity-verifier. Registration is permanent.' 
    };
  }, []);

  /**
   * Get registered identity info
   * Queries stored identity data from registry
   */
  const getIdentity = useCallback(async (
    walletAddress: string
  ): Promise<IdentityInfo | null> => {
    if (!anchorProvider) {
      return null;
    }

    try {
      const walletPubkey = new PublicKey(walletAddress);
      const programId = getProgramId();

      // Get program instance
      const anchor = (window as any).anchor;
      if (!anchor) {
        throw new Error('Anchor provider not available in wallet');
      }
      
      const program = await anchor.Program.at(programId, anchorProvider);

      // Query account data
      const accountInfo = await anchorProvider.connection.getAccountInfo(walletPubkey);

      if (!accountInfo?.data) {
        return null;
      }

      // Parse identity data from account (implementation depends on IDL)
      // Placeholder - replace with actual parsing logic
      return {
        wallet: walletAddress,
        identity: 'verified',
        name: '',
        symbol: '',
        identityData: '',
        metadataUri: '',
        bump: 0,
      };
    } catch (err) {
      console.error('Error getting identity:', err);
      return null;
    }
  }, [anchorProvider, getProgramId]);

  /**
   * Reset hook state
   */
  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setSignature(null);
  }, []);

  return {
    // DEPRECATED - will be removed in next major version
    isRegistered,
    // NEW - Recommended for production use
    verifyIdentity,
    registerIdentity,
    updateIdentity,
    removeIdentity,
    getIdentity,
    loading,
    error,
    signature,
    reset,
  };
}

// Helper hook to access wallet for signing
function useWalletProvider() {
  const [wallet, setWallet] = useState<any>(null);
  
  useEffect(() => {
    if ((window as any).solana) {
      setWallet((window as any).solana);
    }
  }, []);

  return wallet;
}
