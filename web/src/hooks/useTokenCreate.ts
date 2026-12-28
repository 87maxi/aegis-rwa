'use client';

import { useState, useCallback } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey } from '@solana/web3.js';
import { createAssociatedTokenAccountIdempotentInstruction, getAssociatedTokenAddressSync } from '@solana/spl-token';
import { Program } from '@coral-xyz/anchor';
import { TOKEN_MANAGER_PROGRAM_ID } from '@/anchor/token-manager';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';

// Transaction result type
export interface TransactionResult {
  signature: string | null;
  loading: boolean;
  error: string | null;
  success: boolean;
  tokenInfo?: TokenInfo;
}

// Token info for creation result
export interface TokenInfo {
  tokenId: string;
  mint: PublicKey;
  tokenStatePda: PublicKey;
  freezeAuthorityPda: PublicKey;
  decimals: number;
  initialSupply: bigint;
}

/**
 * Hook para crear nuevos tokens RWA con SPL Token-2022
 * 
 * Maneja la creación completa de tokens:
 * - Crear mint account
 * - Crear token state PDA
 * - Configurar autoridades (mint, freeze)
 * - Crear ata inicial para el emisor
 * 
 * @see web/src/anchor/token-manager.ts
 * @see web/src/hooks/useTokenMint.ts para minting posterior
 */
export function useTokenCreate() {
  const { connection } = useConnection();
  const { publicKey, sendTransaction } = useWallet();
  
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);
  const [tokenInfo, setTokenInfo] = useState<TokenInfo | null>(null);

  /**
   * Crear un nuevo token RWA
   * 
   * @param name - Token name (off-chain metadata)
   * @param symbol - Token symbol
   * @param decimals - Token decimals (usualmente 6 para RWA)
   * @param initialSupply - Initial supply to mint
   * @param metadataUri - URI del metadata on-chain/off-chain
   * @returns TransactionResult with signature and token info
   */
  const createToken = useCallback(async (
    name: string,
    symbol: string,
    decimals: number,
    initialSupply: bigint,
    metadataUri: string
  ): Promise<TransactionResult> => {
    if (!publicKey) {
      return { signature: null, loading: false, error: 'Wallet not connected', success: false };
    }

    // Validate inputs
    if (name.trim().length === 0) {
      return { signature: null, loading: false, error: 'Token name is required', success: false };
    }
    if (symbol.trim().length === 0) {
      return { signature: null, loading: false, error: 'Token symbol is required', success: false };
    }
    if (decimals < 0 || decimals > 9) {
      return { signature: null, loading: false, error: 'Decimals must be between 0 and 9', success: false };
    }
    if (initialSupply <= 0n) {
      return { signature: null, loading: false, error: 'Initial supply must be positive', success: false };
    }
    if (metadataUri.trim().length === 0) {
      return { signature: null, loading: false, error: 'Metadata URI is required', success: false };
    }

    try {
      setLoading(true);
      setError(null);
      setSignature(null);
      setTokenInfo(null);

      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;

      if (!programIdStr) {
        throw new Error('Token Manager program ID not configured');
      }

      const programId = new PublicKey(programIdStr);

      // Get recent blockhash
      const { blockhash } = await connection.getLatestBlockhash();

      // Derive token state PDA
      const tokenStatePda = deriveTokenStatePda(publicKey, programId);
      
      // Derive freeze authority PDA
      const freezeAuthorityPda = deriveFrozenPda(tokenStatePda, publicKey, programId);
      
      // Derive mint PDA (mint authority will be tokenStatePda)
      const mintPda = deriveMintPda(tokenStatePda, programId);

      // Prepare instructions
      const instructions: any[] = [];

      // 1. Create token state account
      // Note: Actual implementation depends on token-manager IDL
      // TODO: Add instruction to create token state via token-manager program
      
      // 2. Create mint account (if using custom mint)
      // For now, we'll assume the mint is provided or created externally
      // TODO: Implement mint creation if not provided

      // 3. Create associated token account for the issuer
      const issuerAta = getAssociatedTokenAddressSync(
        mintPda,
        publicKey,
        true // allowOwnerOutsideTokenOwnerProtocol
      );

      const createAtaInstr = createAssociatedTokenAccountIdempotentInstruction(
        publicKey,
        issuerAta,
        publicKey,
        mintPda
      );

      instructions.push(createAtaInstr);

      // 4. Mint initial supply (placeholder)
      // TODO: Add mintTokens instruction with token-manager program
      // const mintInstr = await tokenManagerProgram.methods
      //   .mintTokens(mintPda.toString(), issuerAta.toString(), initialSupply.toString())
      //   .instruction();
      // instructions.push(mintInstr);

      // Create and send transaction (placeholder)
      // For now, return placeholder response
      // TODO: Implement actual transaction building with token-manager IDL
      
      setSignature('pending-implementation');
      return { 
        signature: null, 
        loading: false, 
        error: 'Implementation pending - see token-manager IDL', 
        success: false 
      };
      
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to create token';
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false };
    } finally {
      setLoading(false);
    }
  }, [publicKey, connection, sendTransaction]);

  /**
   * Derive token state PDA
   */
  const deriveTokenStatePda = (owner: PublicKey, programId: PublicKey): PublicKey => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from('token_state'), owner.toBuffer()],
      programId
    );
    return pda;
  };

  /**
   * Derive frozen authority PDA
   */
  const deriveFrozenPda = (tokenStatePda: PublicKey, freezeAuthority: PublicKey, programId: PublicKey): PublicKey => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from('frozen'), tokenStatePda.toBuffer(), freezeAuthority.toBuffer()],
      programId
    );
    return pda;
  };

  /**
   * Derive mint PDA
   */
  const deriveMintPda = (tokenStatePda: PublicKey, programId: PublicKey): PublicKey => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from('mint'), tokenStatePda.toBuffer()],
      programId
    );
    return pda;
  };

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
    setTokenInfo(null);
  }, []);

  return {
    createToken,
    loading,
    error,
    signature,
    tokenInfo,
    reset,
  };
}
