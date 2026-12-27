/**
 * IdentityTab.tsx
 *
 * Tab para operaciones de identity.
 * Orquesta MerkleProofForm para verificación zero-PII (GDPR/ADR-009 compliant).
 * ELIMINADO: IdentityForm (almacena PII on-chain, violación de GDPR).
 * MIGRADO: Todos los usuarios a MerkleProofForm con Merkle root verification.
 */

import React from 'react';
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
  return (
    <div className="max-w-2xl">
      <MerkleProofForm
        currentAuthority={currentAuthority}
        onSuccess={onSuccess}
        onError={onError}
        merkleRoot={merkleRoot}
      />
    </div>
  );
}
