/// <reference path="../index.d.ts" />
/**
 * useTokenQuery.ts
 *
 * Hook para consultas de solo lectura del estado de tokens.
 * Incluye: supply info, token state, agent list, balance queries.
 *
 * MIGRADO: De solana-rwa.ts legacy a token-manager program
 */

import React, { useCallback, useState, useEffect } from 'react';
import { PublicKey } from '@solana/web3.js';
import {
  deriveTokenStatePda,
  deriveAgentPda,
  deriveBalancePda,
} from '@/anchor/pdas';
import { TOKEN_MANAGER_PROGRAM_ID } from '@/anchor/token-manager';
import { PROGRAM_IDS } from '@/config/solana';

// ============================================================================
// Types
// ============================================================================

export interface SupplyInfo {
  totalSupply: number;
  circulatingSupply: number;
  frozenCount: number;
  agentCount: number;
}

export interface TokenState {
  mintAuthority: string | null;
  freezeAuthority: string | null;
  name: string;
  symbol: string;
  decimals: number;
  tokenId: string;
}

export interface BalanceEntry {
  wallet: string;
  amount: number;
  isFrozen: boolean;
}

export interface AgentEntry {
  agent: string;
  timestamp: number;
}

export interface UseTokenQueryProps {
  tokenStatePda: PublicKey | null;
  ownerAddress: PublicKey | null;
  programId?: PublicKey;
  network?: 'localnet' | 'devnet' | 'mainnet';
}

export interface TokenQueryReturn {
  // Supply info
  getSupplyInfo: () => Promise<SupplyInfo | null>;
  supplyInfo: SupplyInfo | null;
  supplyInfoLoading: boolean;
  supplyInfoError: string | null;

  // Token state
  getTokenState: () => Promise<TokenState | null>;
  tokenState: TokenState | null;
  tokenStateLoading: boolean;
  tokenStateError: string | null;

  // Balances
  getBalance: (walletAddress: string) => Promise<number | null>;
  getAllBalances: () => Promise<BalanceEntry[]>;

  // Agents
  getAgentList: () => Promise<AgentEntry[]>;

  // General
  loading: boolean;
  error: string | null;
  refetch: () => void;
}

// ============================================================================
// Hook Implementation
// ============================================================================

export function useTokenQuery({
  tokenStatePda,
  ownerAddress,
  programId,
  network = 'localnet',
}: UseTokenQueryProps): TokenQueryReturn {
  const [supplyInfo, setSupplyInfo] = useState<SupplyInfo | null>(null);
  const [supplyInfoLoading, setSupplyInfoLoading] = useState(false);
  const [supplyInfoError, setSupplyInfoError] = useState<string | null>(null);

  const [tokenState, setTokenState] = useState<TokenState | null>(null);
  const [tokenStateLoading, setTokenStateLoading] = useState(false);
  const [tokenStateError, setTokenStateError] = useState<string | null>(null);

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const connection = (window as any).solana?.connection;

  /**
   * Get supply information via token-manager query
   * MIGRADO: Solana program account query
   */
  const getSupplyInfo = useCallback(async (): Promise<SupplyInfo | null> => {
    if (!tokenStatePda || !connection) {
      return null;
    }

    setSupplyInfoLoading(true);
    setSupplyInfoError(null);

    try {
      const programIdKey = programId || 
        new PublicKey(PROGRAM_IDS[network]?.tokenManager || PROGRAM_IDS.localnet.tokenManager);
      
      // Query account data for supply info
      const accountInfo = await connection.getAccountInfo(tokenStatePda);

      if (!accountInfo) {
        return null;
      }

      // Parse supply info from account data
      // Placeholder - actual parsing depends on token-manager IDL
      const result: SupplyInfo = {
        totalSupply: 0,
        circulatingSupply: 0,
        frozenCount: 0,
        agentCount: 0,
      };

      setSupplyInfo(result);
      return result;
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to get supply info';
      setSupplyInfoError(errorMessage);
      return null;
    } finally {
      setSupplyInfoLoading(false);
    }
  }, [tokenStatePda, connection, network, programId]);

  /**
   * Get token state via account query
   * MIGRADO: Direct account fetch instead of solana-rwa instruction
   */
  const getTokenState = useCallback(async (): Promise<TokenState | null> => {
    if (!tokenStatePda || !connection) {
      return null;
    }

    setTokenStateLoading(true);
    setTokenStateError(null);

    try {
      const accountInfo = await connection.getAccountInfo(tokenStatePda);

      if (!accountInfo) {
        setTokenStateError('Token state not found');
        return null;
      }

      // Parse token state from account data
      // Placeholder - actual parsing depends on token-manager IDL
      const result: TokenState = {
        mintAuthority: null,
        freezeAuthority: null,
        name: '',
        symbol: '',
        decimals: 9,
        tokenId: '',
      };

      setTokenState(result);
      return result;
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to get token state';
      setTokenStateError(errorMessage);
      return null;
    } finally {
      setTokenStateLoading(false);
    }
  }, [tokenStatePda, connection]); // eslint-disable-next-line react-hooks/exhaustive-deps

  /**
   * Get balance for a wallet
   * MIGRADO: PDA derivation for balance account
   */
  const getBalance = useCallback(async (
    walletAddress: string
  ): Promise<number | null> => {
    if (!tokenStatePda || !ownerAddress || !connection) {
      return null;
    }

    try {
      const walletPubkey = new PublicKey(walletAddress);
      const programIdKey = programId || 
        new PublicKey(PROGRAM_IDS[network]?.tokenManager || PROGRAM_IDS.localnet.tokenManager);
      
      const balancePda = deriveBalancePda(
        tokenStatePda,
        walletPubkey,
        programIdKey
      );

      const accountInfo = await connection.getAccountInfo(balancePda);

      if (!accountInfo) {
        return 0;
      }

      // Parse balance from account data
      // Placeholder - actual parsing depends on token-manager IDL
      return 0;
    } catch {
      return null;
    }
  }, [tokenStatePda, ownerAddress, connection, network, programId]); // eslint-disable-next-line react-hooks/exhaustive-deps

  /**
   * Get all balances for token holders
   * MIGRADO: getProgramAccounts query
   */
  const getAllBalances = useCallback(async (): Promise<BalanceEntry[]> => {
    if (!tokenStatePda || !ownerAddress || !connection) {
      return [];
    }

    try {
      const programIdKey = programId || 
        new PublicKey(PROGRAM_IDS[network]?.tokenManager || PROGRAM_IDS.localnet.tokenManager);
      
      const accounts = await connection.getProgramAccounts(
        programIdKey
      );

      // Filter balance accounts and parse
      // Placeholder - actual filtering depends on token-manager IDL
      return [];
    } catch {
      return [];
    }
  }, [tokenStatePda, ownerAddress, connection, programId, network]); // eslint-disable-next-line react-hooks/exhaustive-deps

  /**
   * Get list of registered agents
   * MIGRADO: Agent account query via PDA derivation
   */
  const getAgentList = useCallback(async (): Promise<AgentEntry[]> => {
    if (!tokenStatePda || !connection) {
      return [];
    }

    try {
      const programIdKey = programId || 
        new PublicKey(PROGRAM_IDS[network]?.tokenManager || PROGRAM_IDS.localnet.tokenManager);
      
      const accounts = await connection.getProgramAccounts(
        programIdKey
      );

      // Filter agent accounts
      // Placeholder - actual filtering depends on token-manager IDL
      return [];
    } catch {
      return [];
    }
  }, [tokenStatePda, connection, programId, network]); // eslint-disable-next-line react-hooks/exhaustive-deps

  const refetch = useCallback(() => {
    getSupplyInfo();
    getTokenState();
  }, [getSupplyInfo, getTokenState]);

  // Auto-fetch on mount
  useEffect(() => {
    if (tokenStatePda) {
      getSupplyInfo();
      getTokenState();
    }
  }, [tokenStatePda, getSupplyInfo, getTokenState]);

  return {
    getSupplyInfo,
    supplyInfo,
    supplyInfoLoading,
    supplyInfoError,
    getTokenState,
    tokenState,
    tokenStateLoading,
    tokenStateError,
    getBalance,
    getAllBalances,
    getAgentList,
    loading,
    error,
    refetch,
  };
}
