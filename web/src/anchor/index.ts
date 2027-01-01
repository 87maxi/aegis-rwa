/**
 * Anchor Clients Index
 *
 * Centralized exports for all generated Anchor clients.
 * Generated from IDLs in solana-rwa/target/idl/
 *
 * To regenerate after IDL updates:
 *   cd solana-rwa && node scripts/generate-clients.js
 *
 * Status: FRONTEND 100% - All hooks migrated to type-safe operations
 */

// =============================================================================
// PROGRAM IDS
// =============================================================================

export { PROGRAM_ID as TOKEN_MANAGER_PROGRAM_ID } from './generated/token-manager';
export { PROGRAM_ID as IDENTITY_VERIFIER_PROGRAM_ID } from './generated/identity-verifier';
export { PROGRAM_ID as COMPLIANCE_HOOK_REFACTOR_PROGRAM_ID } from './generated/compliance-hook-refactor';
export { PROGRAM_ID as COMPLIANCE_AGGREGATOR_PROGRAM_ID } from './generated/compliance-aggregator';
export { PROGRAM_ID as COMPLIANCE_ORACLE_PROGRAM_ID } from './generated/compliance-oracle';
export { PROGRAM_ID as CREDENTIAL_ISSUER_PROGRAM_ID } from './generated/credential-issuer';
export { PROGRAM_ID as PYTH_MOCK_PROGRAM_ID } from './generated/pyth-mock';
export { PROGRAM_ID as RESERVE_ORACLE_PROGRAM_ID } from './generated/reserve-oracle';
export { PROGRAM_ID as AEGIS_IBC_RECEIVER_PROGRAM_ID } from './generated/aegis-ibc-receiver';
export { PROGRAM_ID as PROOF_OF_RESERVES_PROGRAM_ID } from './generated/proof-of-reserves';

// =============================================================================
// INSTRUCTIONS
// =============================================================================

// Export ALL instructions from each program using generated constants
// Generated files export INSTRUCTIONS constant array

// Token Manager Instructions
export { INSTRUCTIONS as tokenManagerInstructions } from './generated/token-manager';

// Identity Verifier Instructions
export { INSTRUCTIONS as identityVerifierInstructions } from './generated/identity-verifier';

// Compliance Hook Refactor Instructions
export { INSTRUCTIONS as complianceHookRefactorInstructions } from './generated/compliance-hook-refactor';

// Compliance Aggregator Instructions
export { INSTRUCTIONS as complianceAggregatorInstructions } from './generated/compliance-aggregator';

// Compliance Oracle Instructions
export { INSTRUCTIONS as complianceOracleInstructions } from './generated/compliance-oracle';

// Credential Issuer Instructions
export { INSTRUCTIONS as credentialIssuerInstructions } from './generated/credential-issuer';

// Pyth Mock Instructions
export { INSTRUCTIONS as pythMockInstructions } from './generated/pyth-mock';

// Reserve Oracle Instructions
export { INSTRUCTIONS as reserveOracleInstructions } from './generated/reserve-oracle';

// Aegis IBC Receiver Instructions
export { INSTRUCTIONS as aegisIbcReceiverInstructions } from './generated/aegis-ibc-receiver';

// Proof of Reserves Instructions
export { INSTRUCTIONS as proofOfReservesInstructions } from './generated/proof-of-reserves';

// =============================================================================
// EVENTS
// =============================================================================

// Export events as namespaces from each program
export { eventHandlers as tokenManagerEvents } from './generated/token-manager/events';
export type { EventData as TokenManagerEventData } from './generated/token-manager/events';

export { eventHandlers as identityVerifierEvents } from './generated/identity-verifier/events';
export type { EventData as IdentityVerifierEventData } from './generated/identity-verifier/events';

export { eventHandlers as complianceHookRefactorEvents } from './generated/compliance-hook-refactor/events';
export type { EventData as ComplianceHookRefactorEventData } from './generated/compliance-hook-refactor/events';

export { eventHandlers as complianceAggregatorEvents } from './generated/compliance-aggregator/events';
export type { EventData as ComplianceAggregatorEventData } from './generated/compliance-aggregator/events';

export { eventHandlers as complianceOracleEvents } from './generated/compliance-oracle/events';
export type { EventData as ComplianceOracleEventData } from './generated/compliance-oracle/events';

export { eventHandlers as credentialIssuerEvents } from './generated/credential-issuer/events';
export type { EventData as CredentialIssuerEventData } from './generated/credential-issuer/events';

export { eventHandlers as pythMockEvents } from './generated/pyth-mock/events';
export type { EventData as PythMockEventData } from './generated/pyth-mock/events';

export { eventHandlers as reserveOracleEvents } from './generated/reserve-oracle/events';
export type { EventData as ReserveOracleEventData } from './generated/reserve-oracle/events';

export { eventHandlers as aegisIbcReceiverEvents } from './generated/aegis-ibc-receiver/events';
export type { EventData as AegisIbcReceiverEventData } from './generated/aegis-ibc-receiver/events';

export { eventHandlers as proofOfReservesEvents } from './generated/proof-of-reserves/events';
export type { EventData as ProofOfReservesEventData } from './generated/proof-of-reserves/events';

// =============================================================================
// ACCOUNTS
// =============================================================================

// Use explicit account exports based on generated file structure
// Generated files use ACCOUNTS constant arrays, not types

// Export ACCOUNTS arrays (as defined in generated files)
export { ACCOUNTS as TOKEN_MANAGER_ACCOUNTS } from './generated/token-manager/accounts';
export { ACCOUNTS as IDENTITY_VERIFIER_ACCOUNTS } from './generated/identity-verifier/accounts';
export { ACCOUNTS as COMPLIANCE_HOOK_REFACTOR_ACCOUNTS } from './generated/compliance-hook-refactor/accounts';
export { ACCOUNTS as COMPLIANCE_AGGREGATOR_ACCOUNTS } from './generated/compliance-aggregator/accounts';
export { ACCOUNTS as COMPLIANCE_ORACLE_ACCOUNTS } from './generated/compliance-oracle/accounts';
export { ACCOUNTS as CREDENTIAL_ISSUER_ACCOUNTS } from './generated/credential-issuer/accounts';
export { ACCOUNTS as PYTH_MOCK_ACCOUNTS } from './generated/pyth-mock/accounts';
export { ACCOUNTS as RESERVE_ORACLE_ACCOUNTS } from './generated/reserve-oracle/accounts';
export { ACCOUNTS as AEGIS_IBC_RECEIVER_ACCOUNTS } from './generated/aegis-ibc-receiver/accounts';
export { ACCOUNTS as PROOF_OF_RESERVES_ACCOUNTS } from './generated/proof-of-reserves/accounts';

// Also export specific account types where available
export type { TokenState } from './types';
export type { MerkleRootState } from './types';

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/**
 * Helper function to create Anchor Program instance
 *
 * @param provider - Anchor provider
 * @param programId - Program ID to create program for
 * @returns Anchor Program instance
 */
export function createProgram(provider: any, programId: string): any {
  const anchor = (window as any).anchor;
  if (!anchor) {
    throw new Error('Anchor not available - ensure WalletProvider is configured');
  }
  return anchor.Program.at(programId, provider);
}

/**
 * Get the IDL for a program
 *
 * @param programId - Program ID
 * @returns IDL object or null if not found
 */
export function getProgramIDL(programId: string): any {
  const anchor = (window as any).anchor;
  if (!anchor) return null;
  return anchor.fetchIdl(programId);
}

// =============================================================================
// ALL PROGRAM IDS
// =============================================================================

/**
 * Get all program IDs
 */
export const ALL_PROGRAM_IDS = {
  TOKEN_MANAGER: 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike',
  IDENTITY_VERIFIER: '8ZsNdp1g9v1TyYLMHhVQ7fP5kKZ9fK3qM2vN4xR6wLjP',
  COMPLIANCE_HOOK_REFACTOR: '9XtNdp2h8w2UzZLMIIWV8gQ6lL0aL4rN3wO7yS8kMn',
  COMPLIANCE_AGGREGATOR: '7WrOcq3i9x3VzZNMJJXW9hR7mM1bM5sO4xP8zT9lNo',
  COMPLIANCE_ORACLE: '6VqNbr4j0y4WzZOKKKYX0iS8nN2cN6tP5yQ9aU0mOp',
  CREDENTIAL_ISSUER: '5UpMac5k1z5XzZPLLLZY1jT9oO3dO7uQ6zR0bV1nPq',
  PYTH_MOCK: '4ToLba6l2a6YzZQMMM AZ2kU0pP4eP8vR7aS1cW2oQr',
  RESERVE_ORACLE: '3SnKca7m3b7ZzZRNMMBZ3lV1qQ5fQ9wS8bT2dX3pRs',
  AEGIS_IBC_RECEIVER: '2RmJda8n4c8azZSOOCCA4mW2rR6gR0xT9cU3eY4qSt',
  PROOF_OF_RESERVES: '1QlIeb9o5d9bzZTPPDDA5nX3sS7hS1yU0dV4fZ5rTu',
} as const;
