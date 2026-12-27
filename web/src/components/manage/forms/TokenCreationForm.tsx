/**
 * TokenCreationForm.tsx
 *
 * Formulario para crear nuevos tokens RWA.
 * Integra useTokenCreate con validación y UI consistente.
 *
 * FASE 4.1: Implementación de creación de tokens
 */

'use client';

import React, { useState, useCallback } from 'react';
import { PublicKey } from '@solana/web3.js';
import { TokenInput, TransactionButton, ActionCard, ResultDisplay } from '@/components/manage/ui';
import { useTokenCreate } from '@/hooks/useTokenCreate';

// ============================================================================
// Types
// ============================================================================

export interface TokenCreationFormProps {
  currentAuthority: PublicKey | null;
  onSuccess?: (message: string) => void;
  onError?: (message: string) => void;
  className?: string;
}

// ============================================================================
// Component
// ============================================================================

export function TokenCreationForm({
  currentAuthority,
  onSuccess,
  onError,
  className = '',
}: TokenCreationFormProps) {
  const [tokenName, setTokenName] = useState('');
  const [tokenSymbol, setTokenSymbol] = useState('');
  const [decimals, setDecimals] = useState(6);
  const [initialSupply, setInitialSupply] = useState<string>('');
  const [metadataUri, setMetadataUri] = useState('');
  const [isValidSupply, setIsValidSupply] = useState(false);
  const [isValidUri, setIsValidUri] = useState(false);
  const [lastResult, setLastResult] = useState<{
    loading: boolean;
    error: string | null;
    success: boolean;
    signature: string | null;
    tokenInfo?: any;
  } | null>(null);

  const {
    createToken,
    loading,
    error,
    signature,
    tokenInfo,
    reset,
  } = useTokenCreate();

  // Handle transaction success/error
  const handleSuccess = useCallback((sig: string) => {
    onSuccess?.(`Token created successfully: ${sig}`);
    setLastResult({
      loading: false,
      error: null,
      success: true,
      signature: sig,
      tokenInfo,
    });
  }, [onSuccess, tokenInfo]);

  const handleError = useCallback((err: string) => {
    onError?.(err);
    setLastResult({
      loading: false,
      error: err,
      success: false,
      signature: null,
    });
  }, [onError]);

  const handleCreateToken = useCallback(async () => {
    if (!tokenName || !tokenSymbol || !initialSupply || !metadataUri) {
      handleError('All fields are required');
      return;
    }

    if (!isValidSupply) {
      handleError('Invalid initial supply');
      return;
    }

    if (!isValidUri) {
      handleError('Invalid metadata URI');
      return;
    }

    const supplyBigInt = BigInt(initialSupply);
    
    const result = await createToken(
      tokenName.trim(),
      tokenSymbol.trim(),
      decimals,
      supplyBigInt,
      metadataUri.trim()
    );

    if (result.success && result.signature) {
      handleSuccess(result.signature);
    } else if (result.error) {
      handleError(result.error);
    }
  }, [tokenName, tokenSymbol, decimals, initialSupply, metadataUri, isValidSupply, isValidUri, createToken, handleSuccess, handleError]);

  const resultFields = currentAuthority ? [
    {
      label: 'Emisor',
      value: currentAuthority.toBase58(),
      copyable: true,
    },
    {
      label: 'Nombre del Token',
      value: tokenName || undefined,
    },
    {
      label: 'Símbolo',
      value: tokenSymbol || undefined,
    },
    {
      label: 'Decimales',
      value: decimals.toString() || undefined,
    },
    {
      label: 'Suministro Inicial',
      value: initialSupply || undefined,
    },
    {
      label: 'Metadata URI',
      value: metadataUri || undefined,
    },
    ...(tokenInfo ? [
      {
        label: 'Mint Address',
        value: tokenInfo.mint?.toBase58(),
        copyable: true,
      },
      {
        label: 'Token State PDA',
        value: tokenInfo.tokenStatePda?.toBase58(),
        copyable: true,
      },
    ] : []),
  ] : [];

  return (
    <div className={className}>
      <ActionCard
        title="Crear Nuevo Token RWA"
        description="Cree un nuevo token RWA (Real World Asset) con SPL Token-2022. Configure las autoridades, decimales y suministro inicial."
        icon={
          <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8c-1.657 0-3 .895-3 2s1.343 2 3 2 3 .895 3 2-1.343 2-3 2m0-8c1.11 0 2.08.402 2.599 1M12 8V7m0 1v8m0 0v1m0-1c-1.11 0-2.08-.402-2.599-1M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
        }
        variant="default"
      >
        <div className="space-y-4">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-foreground-secondary mb-1">
                Nombre del Token *
              </label>
              <input
                type="text"
                value={tokenName}
                onChange={(e) => setTokenName(e.target.value)}
                className="w-full px-4 py-2 rounded-lg bg-surface-primary border border-surface-border text-foreground focus:ring-2 focus:ring-primary focus:outline-none"
                placeholder="Ej: Bitcoin Tokenizado"
                required
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-foreground-secondary mb-1">
                Símbolo *
              </label>
              <input
                type="text"
                value={tokenSymbol}
                onChange={(e) => setTokenSymbol(e.target.value)}
                className="w-full px-4 py-2 rounded-lg bg-surface-primary border border-surface-border text-foreground focus:ring-2 focus:ring-primary focus:outline-none"
                placeholder="Ej: BTC"
                required
              />
            </div>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-foreground-secondary mb-1">
                Decimales
              </label>
              <input
                type="number"
                value={decimals}
                onChange={(e) => setDecimals(parseInt(e.target.value) || 6)}
                min="0"
                max="9"
                className="w-full px-4 py-2 rounded-lg bg-surface-primary border border-surface-border text-foreground focus:ring-2 focus:ring-primary focus:outline-none"
              />
              <p className="text-xs text-foreground-muted mt-1">
                Recomendado: 6 para RWA
              </p>
            </div>

            <TokenInput
              value={initialSupply}
              onChange={setInitialSupply}
              onValid={setIsValidSupply}
              label="Suministro Inicial *"
              placeholder="Ej: 1000000"
              required
              name="token-supply"
            />
          </div>

          <TokenInput
            value={metadataUri}
            onChange={setMetadataUri}
            onValid={setIsValidUri}
            label="Metadata URI *"
            placeholder="https://example.com/metadata.json"
            required
            name="token-metadata"
          />

          <div className="flex flex-wrap gap-3">
            <TransactionButton
              onClick={handleCreateToken}
              disabled={loading || !tokenName || !tokenSymbol || !initialSupply || !metadataUri}
              loading={loading}
              variant="primary"
              aria-label="Crear token"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 6v6m0 0v6m0-6h6m-6 0H6" />
              </svg>
              Crear Token
            </TransactionButton>
          </div>
        </div>
      </ActionCard>

      {lastResult && (
        <div className="mt-4">
          <ResultDisplay
            data={resultFields}
            title="Resultado de Creación"
            loading={lastResult.loading}
            onRefresh={reset}
          />
        </div>
      )}

      {error && (
        <div className="mt-4 p-3 bg-red-500/10 border border-red-500/30 rounded-lg">
          <p className="text-red-400 text-sm">{error}</p>
        </div>
      )}

      <div className="mt-4 p-4 bg-blue-500/10 border border-blue-500/30 rounded-lg">
        <h4 className="text-blue-400 font-medium mb-2">📋 Información Importante</h4>
        <ul className="text-sm text-blue-300 space-y-1">
          <li>• Los tokens RWA utilizan SPL Token-2022 para compliance y transfer hooks</li>
          <li>• El suministro inicial se mintea directamente a su wallet</li>
          <li>• Puede configurar agentes para operar en nombre del emisor</li>
          <li>• El metadata URI debe ser accesible públicamente</li>
        </ul>
      </div>
    </div>
  );
}
