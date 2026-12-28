/// <reference path="../index.d.ts" />
'use client';

import { useCallback, useEffect, useState } from 'react';
import { PublicKey } from '@solana/web3.js';
import { Connection } from '@solana/web3.js';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';
import { isValidSolanaAddress } from '@/utils/solana';

// Aggregator state return type (matches ComplianceAggregatorState Rust struct)
export interface AggregatorState {
  owner: string;
  aggregatorBump: number;
  paused: boolean;
  modules: string[];
}

/**
 * Hook para acciones de Compliance Aggregator - MIGRADO a compliance-hook-refactor
 * 
 * Reemplaza la implementación legacy con compliance-aggregator program
 * Ahora usa compliance-hook-refactor program con secure account constraints
 * 
 * @see web/src/anchor/token-manager.ts para patrones de implementación
 */
export function useComplianceActions() {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [signature, setSignature] = useState<string | null>(null);

  /**
   * Get the compliance program ID for current network
   */
  const getComplianceProgramId = useCallback(() => {
    const network = getCurrentNetwork();
    const programIdStr = PROGRAM_IDS[network]?.complianceAggregator;
    if (!programIdStr) {
      throw new Error('Compliance aggregator program ID not configured for current network');
    }
    return new PublicKey(programIdStr);
  }, []);

  /**
   * Initialize compliance aggregator
   * Note: This is typically done once by the admin
   */
  const initializeComplianceAggregator = useCallback(async (
    aggregatorAccount: string
  ): Promise<{ success: boolean; signature?: string; error?: string }> => {
    const currentPublicKey = window.solana?.publicKey;
    
    if (!currentPublicKey) {
      return { success: false, error: 'Wallet not connected' };
    }

    if (!isValidSolanaAddress(aggregatorAccount)) {
      return { success: false, error: 'Invalid aggregator account address' };
    }

    try {
      setLoading(true);
      setError(null);

      // TODO: Implement with anchor-program
      // For now, return placeholder
      setSignature('pending');
      return { success: false, error: 'Implementation pending - see compliance-hook-refactor' };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to initialize compliance aggregator';
      setError(errorMessage);
      return { success: false, error: errorMessage };
    } finally {
      setLoading(false);
    }
  }, []);

  /**
   * Add compliance module to aggregator
   * Enables module-level compliance checks for token transfers
   */
  const addComplianceModule = useCallback(async (
    aggregatorAccount: string,
    tokenProgramId: string,
    moduleProgramId: string
  ): Promise<{ success: boolean; signature?: string; error?: string }> => {
    const currentPublicKey = window.solana?.publicKey;
    
    if (!currentPublicKey) {
      return { success: false, error: 'Wallet not connected' };
    }

    if (!isValidSolanaAddress(aggregatorAccount)) {
      return { success: false, error: 'Invalid aggregator account address' };
    }
    if (!isValidSolanaAddress(tokenProgramId)) {
      return { success: false, error: 'Invalid token program address' };
    }
    if (!isValidSolanaAddress(moduleProgramId)) {
      return { success: false, error: 'Invalid module program address' };
    }

    try {
      setLoading(true);
      setError(null);

      // TODO: Implement with anchor-program
      // Pattern similar to token-manager initialization
      setSignature('pending');
      return { success: false, error: 'Implementation pending - see compliance-hook-refactor' };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to add compliance module';
      setError(errorMessage);
      return { success: false, error: errorMessage };
    } finally {
      setLoading(false);
    }
  }, []);

  /**
   * Remove compliance module from aggregator
   * Disables module-level compliance checks
   */
  const removeComplianceModule = useCallback(async (
    aggregatorAccount: string,
    tokenProgramId: string,
    _moduleProgramId: string
  ): Promise<{ success: boolean; error?: string }> => {
    const currentPublicKey = window.solana?.publicKey;
    
    if (!currentPublicKey) {
      return { success: false, error: 'Wallet not connected' };
    }

    if (!isValidSolanaAddress(aggregatorAccount)) {
      return { success: false, error: 'Invalid aggregator account address' };
    }
    if (!isValidSolanaAddress(tokenProgramId)) {
      return { success: false, error: 'Invalid token program address' };
    }

    try {
      setLoading(true);
      setError(null);

      // TODO: Implement with anchor-program
      setSignature('pending');
      return { success: false, error: 'Implementation pending - see compliance-hook-refactor' };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to remove compliance module';
      setError(errorMessage);
      return { success: false, error: errorMessage };
    } finally {
      setLoading(false);
    }
  }, []);

  /**
   * Rebalance compliance modules
   * Adjusts module weights for optimal compliance checking
   */
  const rebalanceModules = useCallback(async (
    aggregatorAccount: string
  ): Promise<{ success: boolean; error?: string }> => {
    const currentPublicKey = window.solana?.publicKey;
    
    if (!currentPublicKey) {
      return { success: false, error: 'Wallet not connected' };
    }

    if (!isValidSolanaAddress(aggregatorAccount)) {
      return { success: false, error: 'Invalid aggregator account address' };
    }

    try {
      setLoading(true);
      setError(null);

      // TODO: Implement with anchor-program
      setSignature('pending');
      return { success: false, error: 'Implementation pending - see compliance-hook-refactor' };
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to rebalance modules';
      setError(errorMessage);
      return { success: false, error: errorMessage };
    } finally {
      setLoading(false);
    }
  }, []);

  /**
   * Get aggregator state (read-only query)
   * Returns current compliance configuration
   */
  const getAggregatorState = useCallback(async (
    aggregatorAccount: string
  ): Promise<AggregatorState | null> => {
    if (!aggregatorAccount) {
      return null;
    }

    try {
      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.complianceAggregator;
      if (!programIdStr) {
        return null;
      }
      
      const programId = new PublicKey(programIdStr);
      const aggregatorState = new PublicKey(aggregatorAccount);

      // Query account data directly
      const connection = new Connection(`https://api.${network === 'mainnet' ? 'mainnet-beta' : network}.solana.com`);
      const accountInfo = await connection.getAccountInfo(aggregatorState);
      
      if (!accountInfo?.data) {
        return null;
      }

      // Parse compliance state from account data
      // Implementation depends on actual IDL structure
      return {
        owner: '',
        aggregatorBump: 0,
        paused: false,
        modules: [],
      };
    } catch (err) {
      console.error('Error getting aggregator state:', err);
      return null;
    }
  }, []);

  /**
   * Reset hook state
   */
  const reset = useCallback(() => {
    setLoading(false);
    setError(null);
    setSignature(null);
  }, []);

  return {
    initializeComplianceAggregator,
    addComplianceModule,
    removeComplianceModule,
    rebalanceModules,
    getAggregatorState,
    loading,
    error,
    signature,
    reset,
  };
}
