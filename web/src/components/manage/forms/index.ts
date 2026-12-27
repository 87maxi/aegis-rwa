export { BaseTransferForm } from './BaseTransferForm';
export type { BaseTransferFormProps, TransferOperationType } from './BaseTransferForm';

export { FreezeForm } from './FreezeForm';
export type { FreezeFormProps } from './FreezeForm';

export { AgentForm } from './AgentForm';
export type { AgentFormProps } from './AgentForm';

export { AuthorityTransferForm } from './AuthorityTransferForm';
export type { AuthorityTransferFormProps } from './AuthorityTransferForm';

export { ComplianceForm } from './ComplianceForm';
export type { ComplianceFormProps } from './ComplianceForm';

export { MerkleProofForm } from './MerkleProofForm';
export type { MerkleProofFormProps } from './MerkleProofForm';

export { TokenCreationForm } from './TokenCreationForm';
export type { TokenCreationFormProps } from './TokenCreationForm';

/**
 * 📋 GDPR/ADR-009 COMPLIANT:
 * - MerkleProofForm: Verificación de identidad sin PII on-chain
 *
 * ⚠️ LEGACY REMOVED:
 * - IdentityForm: ELIMINADO (almacena PII on-chain, violación de GDPR)
 *
 * IdentityForm was deprecated and removed in favor of MerkleProofForm
 * which uses Merkle root verification without storing personal data on-chain.
 */
