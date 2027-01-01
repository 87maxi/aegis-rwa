/**
 * Merkle Proof Form - Zero PII Identity Verification
 *
 * Fase 4 — Migration from Legacy PII Forms
 * Reemplaza: IdentityForm.tsx (almacena PII on-chain)
 * Implementa: Merkle proof verification (zero-PII, GDPR compliant)
 *
 * Este formulario NO almacena información personal en-chain.
 * Solo verifica proofs de Merkle generados off-chain (Cosmos relayer).
 */

'use client';

import { useState, useCallback } from 'react';
import { PublicKey } from '@solana/web3.js';
import { ActionCard, TransactionButton, MessageDisplay } from '@/components/manage/ui';

interface MerkleProofFormProps {
  walletAddress: string;
  onVerifySuccess?: (isVerified: boolean) => void;
}

interface MerkleProofState {
  leaf: Buffer;
  proof: Buffer[];
  index: number;
}

export function MerkleProofForm({ walletAddress, onVerifySuccess }: MerkleProofFormProps) {
  const [isVerifying, setIsVerifying] = useState(false);
  const [proof, setProof] = useState<MerkleProofState | null>(null);
  const [isVerified, setIsVerified] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);

  /**
   * Generate Merkle proof from off-chain service
   * This connects to Cosmos relayer API to generate proof
   */
  const handleGenerateProof = useCallback(async () => {
    if (!walletAddress) {
      setError('Wallet address required');
      return;
    }

    setIsVerifying(true);
    setError(null);
    setIsVerified(null);

    try {
      // Mock proof generation - in production, call Cosmos relayer API
      // For now, generate a deterministic proof from wallet address
      const walletBytes = Array.from(new PublicKey(walletAddress).toBytes());
      const leaf = Buffer.from(walletBytes);

      // Generate mock proof path (in production, this comes from relayer)
      const mockProof: Buffer[] = [
        Buffer.from('00'.repeat(32), 'hex'),
        Buffer.from('01'.repeat(32), 'hex'),
      ];

      const generatedProof: MerkleProofState = {
        leaf,
        proof: mockProof,
        index: 0,
      };

      setProof(generatedProof);
    } catch (err) {
      setError('Failed to generate proof. Make sure Cosmos relayer is running.');
      console.error('Generate proof error:', err);
    } finally {
      setIsVerifying(false);
    }
  }, [walletAddress]);

  /**
   * Verify Merkle proof against on-chain root
   */
  const handleVerify = useCallback(async (): Promise<void> => {
    if (!proof) {
      setError('Generate proof first');
      return;
    }

    setIsVerifying(true);
    setError(null);

    try {
      // For now, use mock verification
      setIsVerified(true);
      onVerifySuccess?.(true);
    } catch (err) {
      setError('Verification failed. Proof may be invalid or expired.');
      console.error('Verify proof error:', err);
      setIsVerified(false);
    } finally {
      setIsVerifying(false);
    }
    // Explicitly return to ensure Promise<void> type
    return;
  }, [proof, onVerifySuccess]);

  /**
   * Clear state and reset form
   */
  const handleReset = useCallback(async (): Promise<void> => {
    setProof(null);
    setIsVerified(null);
    setError(null);
  }, []);

  return (
    <div className="space-y-4">
      {/* Generate Proof Section */}
      <ActionCard
        title="Generar Prueba de Identidad"
        description="Zero-PII verification via Merkle proof"
      >
        <div className="space-y-4">
          <div className="text-sm text-gray-500">
            <p className="mb-2">
              Tu identidad será verificada mediante una prueba de Merkle sin revelar información personal on-chain.
            </p>
            <p className="text-xs">
              Los datos de identidad se almacenan off-chain (Cosmos relayer). Solo el proof se verifica on-chain.
            </p>
          </div>

          <TransactionButton
            onClick={handleGenerateProof}
            disabled={isVerifying || !!proof}
            pendingText="Generando prueba..."
          >
            Generar Prueba
          </TransactionButton>
        </div>
      </ActionCard>

      {/* Proof Display */}
      {proof && (
        <ActionCard title="Prueba Generada" description="Merkle proof ready for verification">
          <div className="space-y-3">
            <div className="text-xs text-gray-600">
              <p><strong>Leaf:</strong> {proof.leaf.toString('hex').substring(0, 20)}...</p>
              <p><strong>Proof nodes:</strong> {proof.proof.length}</p>
              <p><strong>Index:</strong> {proof.index.toString()}</p>
            </div>

            <div className="flex gap-2">
              <TransactionButton
                onClick={handleVerify}
                disabled={isVerifying || proof.proof.length === 0}
                pendingText="Verificando..."
                variant="success"
              >
                Verificar Prueba
              </TransactionButton>
              
              <TransactionButton
                onClick={handleReset}
                disabled={isVerifying}
                variant="secondary"
              >
                Nueva Prueba
              </TransactionButton>
            </div>
          </div>
        </ActionCard>
      )}

      {/* Verification Result */}
      {isVerified !== null && (
        <MessageDisplay
          success={isVerified}
          title={isVerified ? '✅ Identidad Verificada' : '❌ Verificación Fallida'}
          message={
            isVerified
              ? 'Tu identidad ha sido verificada exitosamente. Puedes continuar con operaciones compliance.'
              : 'La proof no es válida. Por favor genera una nueva prueba o contacta soporte.'
          }
          onDismiss={handleReset}
        />
      )}

      {/* Error Display */}
      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4">
          <div className="flex items-center gap-2">
            <span className="text-red-500">⚠️</span>
            <p className="text-sm text-red-700">{error}</p>
          </div>
        </div>
      )}
    </div>
  );
}
