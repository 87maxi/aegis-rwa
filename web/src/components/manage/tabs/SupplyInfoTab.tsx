/**
 * SupplyInfoTab.tsx
 *
 * Tab para información de supply (solo lectura).
 * Utiliza useTokenQuery para obtener datos.
 */

import React, { useState, useCallback } from 'react';
import { ActionCard, ResultDisplay } from '../ui';
import { useTokenQuery } from '@/hooks/useTokenQuery';
import type { PublicKey } from '@solana/web3.js';

// ============================================================================
// Types
// ============================================================================

interface SupplyInfoTabProps {
  tokenStatePda: PublicKey | null;
  ownerAddress: PublicKey | null;
  programId: PublicKey;
}

interface ParsedTokenState {
  name?: string;
  symbol?: string;
  decimals?: number;
  totalSupply?: bigint;
  circulatingSupply?: bigint;
  frozenCount?: number;
  agentCount?: number;
}

// ============================================================================
// Component
// ============================================================================

export function SupplyInfoTab({
  tokenStatePda,
  ownerAddress,
  programId,
}: SupplyInfoTabProps) {
  const {
    queryToken,
    queryTokens,
    tokens,
    loading,
    error,
    reset,
  } = useTokenQuery();

  const [parsedState, setParsedState] = useState<ParsedTokenState | null>(null);
  const [fetching, setFetching] = useState(false);
  const [fetchError, setFetchError] = useState<string | null>(null);

  /**
   * Fetch and parse token state
   */
  const handleRefresh = useCallback(async () => {
    if (!tokenStatePda || !programId) {
      return;
    }

    setFetching(true);
    setFetchError(null);

    try {
      // Query the specific token
      const tokenState = await queryToken(tokenStatePda);

      if (tokenState) {
        // Parse and store token state
        setParsedState({
          name: 'Aegis RWA Token', // Placeholder - should come from actual token metadata
          symbol: 'Aegis',
          decimals: tokenState.decimals,
          totalSupply: tokenState.supply,
          circulatingSupply: tokenState.supply,
          frozenCount: 0, // Placeholder - needs to be queried from freeze accounts
          agentCount: 0,  // Placeholder - needs to be queried from agent accounts
        });
      } else {
        setParsedState(null);
      }
    } catch (err: any) {
      const errorMessage = err?.message || 'Failed to fetch token state';
      console.error('Fetch token state error:', err);
      setFetchError(errorMessage);
    } finally {
      setFetching(false);
    }
  }, [tokenStatePda, programId, queryToken]);

  const resultFields = [
    {
      label: 'Total Supply',
      value: parsedState?.totalSupply ? parsedState.totalSupply.toString() : '-',
    },
    {
      label: 'Circulating Supply',
      value: parsedState?.circulatingSupply ? parsedState.circulatingSupply.toString() : '-',
    },
    {
      label: 'Frozen Count',
      value: parsedState?.frozenCount ?? '-',
    },
    {
      label: 'Agent Count',
      value: parsedState?.agentCount ?? '-',
    },
    {
      label: 'Name',
      value: parsedState?.name ?? '-',
    },
    {
      label: 'Symbol',
      value: parsedState?.symbol ?? '-',
    },
    {
      label: 'Decimals',
      value: parsedState?.decimals ?? '-',
    },
  ];

  return (
    <div className="max-w-2xl">
      <ActionCard
        title="Información del Token"
        description="Visualiza el supply total, circulating supply, cuentas congeladas y agentes del token."
        icon={
          <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
        }
        variant="default"
      >
        <div className="space-y-4">
          <button
            onClick={handleRefresh}
            disabled={fetching || !tokenStatePda}
            className="w-full px-6 py-3 bg-gradient-to-r from-primary to-secondary text-white rounded-xl font-semibold hover:opacity-90 transition-all disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {fetching ? 'Cargando...' : 'Actualizar Datos'}
          </button>

          {(fetchError) && (
            <div className="p-3 bg-red-500/10 border border-red-500/30 rounded-lg">
              <p className="text-red-400 text-sm">
                {fetchError}
              </p>
            </div>
          )}
        </div>
      </ActionCard>

      <ResultDisplay
        data={resultFields}
        title="Detalles"
        loading={fetching}
        onRefresh={handleRefresh}
      />
    </div>
  );
}
