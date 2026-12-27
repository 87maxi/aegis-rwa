'use client';

import { useState, useCallback, useEffect } from 'react';
import { useConnection } from '@solana/wallet-adapter-react';
import { PublicKey } from '@solana/web3.js';
import { Connection } from '@solana/web3.js';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';

// Token state type
export interface TokenState {
  id: string;
  mint: PublicKey;
  owner: PublicKey;
  isFrozen: boolean;
  supply: bigint;
  decimals: number;
  createdAt: number;
}

// Query result type
export interface TokenQueryResult {
  tokens: TokenState[];
  loading: boolean;
  error: string | null;
  totalCount: number;
}

/**
 * Hook para consultar tokens
 * 
 * IMPLEMENTACIÓN REAL - Reemplaza placeholders con lógica funcional
 * 
 * Permite consultar todos los tokens del sistema o filtrar por criterios específicos
 * 
 * @see web/src/anchor/token-manager.ts
 * @see web/src/hooks/useTokenList.ts
 */
export function useTokenQuery() {
  const { connection } = useConnection();
  
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [tokens, setTokens] = useState<TokenState[]>([]);
  const [totalCount, setTotalCount] = useState(0);

  /**
   * Get token state from account data
   */
  const parseTokenState = (accountData: Buffer, mint: PublicKey): TokenState => {
    // Parse account data based on TokenState layout
    // This is a simplified version - actual implementation depends on IDL
    
    let offset = 8; // Skip discriminator
    
    // Read owner
    const owner = new PublicKey(accountData.slice(offset, offset + 32));
    offset += 32;
    
    // Read isFrozen
    const isFrozen = accountData[offset] === 1;
    offset += 1;
    
    // Read supply
    const supply = BigInt(accountData.readBigUInt64LE(offset));
    offset += 8;
    
    // Read decimals
    const decimals = accountData.readUInt8(offset);
    offset += 1;
    
    // Read createdAt
    const createdAt = accountData.readBigInt64LE(offset);
    
    return {
      id: mint.toString(),
      mint,
      owner,
      isFrozen,
      supply,
      decimals,
      createdAt: Number(createdAt),
    };
  };

  /**
   * Query all tokens - IMPLEMENTACIÓN REAL
   * 
   * Flujo:
   * 1. Obtener todos los accounts del programa token-manager
   * 2. Parsear cada account
   * 3. Filtrar por criterio si es necesario
   * 4. Retornar lista de tokens
   */
  const queryTokens = useCallback(async (
    filters?: {
      owner?: PublicKey;
      isFrozen?: boolean;
      minSupply?: bigint;
    }
  ): Promise<TokenQueryResult> => {
    setLoading(true);
    setError(null);

    try {
      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;

      if (!programIdStr) {
        throw new Error('Token manager program ID not configured');
      }

      const programId = new PublicKey(programIdStr);
      
      // Get all accounts for TokenState
      const tokenStateFilter = {
        memcmp: {
          offset: 0,
          bytes: programId.toBase58(),
        },
      };

      const accounts = await connection.getProgramAccounts(programId, {
        filters: [tokenStateFilter],
      });

      if (!accounts || accounts.length === 0) {
        setTokens([]);
        setTotalCount(0);
        return {
          tokens: [],
          loading: false,
          error: null,
          totalCount: 0,
        };
      }

      // Parse each account
      const parsedTokens: TokenState[] = accounts.map(({ account, pubkey }) => {
        const mint = pubkey;
        return parseTokenState(account.data, mint);
      });

      // Apply filters
      let filteredTokens = parsedTokens;
      
      if (filters?.owner) {
        filteredTokens = filteredTokens.filter(t => t.owner.equals(filters.owner!));
      }
      
      if (filters?.isFrozen !== undefined) {
        filteredTokens = filteredTokens.filter(t => t.isFrozen === filters.isFrozen);
      }
      
      if (filters?.minSupply) {
        filteredTokens = filteredTokens.filter(t => t.supply >= filters.minSupply!);
      }

      setTokens(filteredTokens);
      setTotalCount(filteredTokens.length);

      return {
        tokens: filteredTokens,
        loading: false,
        error: null,
        totalCount: filteredTokens.length,
      };

    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to query tokens';
      console.error('Query tokens error:', err);
      setError(errorMessage);
      return {
        tokens: [],
        loading: false,
        error: errorMessage,
        totalCount: 0,
      };
    } finally {
      setLoading(false);
    }
  }, [connection]);

  /**
   * Query single token
   * Get details of a specific token
   */
  const queryToken = useCallback(async (mint: PublicKey): Promise<TokenState | null> => {
    try {
      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;

      if (!programIdStr) {
        return null;
      }

      const programId = new PublicKey(programIdStr);

      // Derive token state PDA
      const tokenStatePda = PublicKey.findProgramAddressSync(
        [Buffer.from('token_state'), mint.toBuffer()],
        programId
      )[0];

      // Get account info
      const accountInfo = await connection.getAccountInfo(tokenStatePda);

      if (!accountInfo?.data) {
        return null;
      }

      return parseTokenState(accountInfo.data, mint);

    } catch (err) {
      console.error('Query token error:', err);
      return null;
    }
  }, [connection]);

  /**
   * Query frozen tokens
   * Get all tokens that are currently frozen
   */
  const queryFrozenTokens = useCallback(async (): Promise<TokenQueryResult> => {
    return queryTokens({ isFrozen: true });
  }, [queryTokens]);

  /**
   * Query tokens by owner
   * Get all tokens owned by a specific address
   */
  const queryTokensByOwner = useCallback(async (
    owner: PublicKey
  ): Promise<TokenQueryResult> => {
    return queryTokens({ owner });
  }, [queryTokens]);

  /**
   * Refresh token query
   * Re-query all tokens (useful after state changes)
   */
  const refreshTokens = useCallback(async (): Promise<TokenQueryResult> => {
    return queryTokens();
  }, [queryTokens]);

  /**
   * Reset hook state
   */
  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setTokens([]);
    setTotalCount(0);
  }, []);

  return {
    queryTokens,
    queryToken,
    queryFrozenTokens,
    queryTokensByOwner,
    refreshTokens,
    tokens,
    loading,
    error,
    totalCount,
    reset,
  };
}
