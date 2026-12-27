/**
 * IdentityTab.tsx
 *
 * Tab para operaciones de identity.
 * Orquesta MerkleProofForm para verificación zero-PII (GDPR/ADR-009 compliant).
 * ELIMINADO: IdentityForm (almacena PII on-chain, violación de GDPR).
 * MIGRADO: Todos los usuarios a MerkleProofForm con Merkle root verification.
 */

import React, { useState, useCallback } from 'react';
import { MerkleProofForm } from '../forms';

// ============================================================================
// Types
// ============================================================================

interface IdentityTabProps {
  currentAuthority: import('@solana/web3.js').PublicKey | null;
  onSuccess?: (message: string) => void;
  onError?: (message: string) => void;
  merkleRoot?: string;
}

// ============================================================================
// Component
// ============================================================================

export function IdentityTab({
  currentAuthority,
  onSuccess,
  onError,
  merkleRoot,
}: IdentityTabProps) {
  const [walletAddress, setWalletAddress] = useState('');

  const handleVerifySuccess = useCallback((isVerified: boolean) => {
    if (isVerified) {
      onSuccess?.('Identity verified successfully via Merkle proof');
    } else {
      onError?.('Identity not found in Merkle tree');
    }
  }, [onSuccess, onError]);

  return (
    <div className="max-w-2xl">
      <div className="mb-4">
        <label className="block text-sm font-medium text-foreground-secondary mb-1">
          Wallet Address
        </label>
        <input
          type="text"
          value={walletAddress}
          onChange={(e) => setWalletAddress(e.target.value)}
          className="w-full px-4 py-2 rounded-lg bg-surface-primary border border-surface-border text-foreground focus:ring-2 focus:ring-primary focus:outline-none"
          placeholder="Ingrese la wallet address"
        />
      </div>

      <MerkleProofForm
        walletAddress={walletAddress}
        onVerifySuccess={handleVerifySuccess}
      />
    </div>
  );
}
