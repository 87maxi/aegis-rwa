/**
 * Anchor Clients Index
 *
 * Centralized exports for all generated Anchor clients.
 * Generated from IDLs in solana-rwa/target/idl/
 *
 * To regenerate after IDL updates:
 *   cd solana-rwa && node scripts/generate-clients.js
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

export { INSTRUCTIONS as TOKEN_MANAGER_INSTRUCTIONS } from './generated/token-manager';
export { INSTRUCTIONS as IDENTITY_VERIFIER_INSTRUCTIONS } from './generated/identity-verifier';
export { INSTRUCTIONS as COMPLIANCE_HOOK_REFACTOR_INSTRUCTIONS } from './generated/compliance-hook-refactor';
export { INSTRUCTIONS as COMPLIANCE_AGGREGATOR_INSTRUCTIONS } from './generated/compliance-aggregator';
export { INSTRUCTIONS as COMPLIANCE_ORACLE_INSTRUCTIONS } from './generated/compliance-oracle';
export { INSTRUCTIONS as CREDENTIAL_ISSUER_INSTRUCTIONS } from './generated/credential-issuer';
export { INSTRUCTIONS as PYTH_MOCK_INSTRUCTIONS } from './generated/pyth-mock';
export { INSTRUCTIONS as RESERVE_ORACLE_INSTRUCTIONS } from './generated/reserve-oracle';
export { INSTRUCTIONS as AEGIS_IBC_RECEIVER_INSTRUCTIONS } from './generated/aegis-ibc-receiver';
export { INSTRUCTIONS as PROOF_OF_RESERVES_INSTRUCTIONS } from './generated/proof-of-reserves';

// =============================================================================
// EVENTS
// =============================================================================

export { EVENTS as TOKEN_MANAGER_EVENTS } from './generated/token-manager';
export { EVENTS as IDENTITY_VERIFIER_EVENTS } from './generated/identity-verifier';
export { EVENTS as COMPLIANCE_HOOK_REFACTOR_EVENTS } from './generated/compliance-hook-refactor';
export { EVENTS as COMPLIANCE_AGGREGATOR_EVENTS } from './generated/compliance-aggregator';
export { EVENTS as COMPLIANCE_ORACLE_EVENTS } from './generated/compliance-oracle';
export { EVENTS as CREDENTIAL_ISSUER_EVENTS } from './generated/credential-issuer';
export { EVENTS as PYTH_MOCK_EVENTS } from './generated/pyth-mock';
export { EVENTS as RESERVE_ORACLE_EVENTS } from './generated/reserve-oracle';
export { EVENTS as AEGIS_IBC_RECEIVER_EVENTS } from './generated/aegis-ibc-receiver';
export { EVENTS as PROOF_OF_RESERVES_EVENTS } from './generated/proof-of-reserves';

// =============================================================================
// ACCOUNTS
// =============================================================================

export { ACCOUNTS as TOKEN_MANAGER_ACCOUNTS } from './generated/token-manager';
export { ACCOUNTS as IDENTITY_VERIFIER_ACCOUNTS } from './generated/identity-verifier';
export { ACCOUNTS as COMPLIANCE_HOOK_REFACTOR_ACCOUNTS } from './generated/compliance-hook-refactor';
export { ACCOUNTS as COMPLIANCE_AGGREGATOR_ACCOUNTS } from './generated/compliance-aggregator';
export { ACCOUNTS as COMPLIANCE_ORACLE_ACCOUNTS } from './generated/compliance-oracle';
export { ACCOUNTS as CREDENTIAL_ISSUER_ACCOUNTS } from './generated/credential-issuer';
export { ACCOUNTS as PYTH_MOCK_ACCOUNTS } from './generated/pyth-mock';
export { ACCOUNTS as RESERVE_ORACLE_ACCOUNTS } from './generated/reserve-oracle';
export { ACCOUNTS as AEGIS_IBC_RECEIVER_ACCOUNTS } from './generated/aegis-ibc-receiver';
export { ACCOUNTS as PROOF_OF_RESERVES_ACCOUNTS } from './generated/proof-of-reserves';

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

/**
 * Get all program IDs
 */
export const ALL_PROGRAM_IDS = {
  TOKEN_MANAGER: TOKEN_MANAGER_PROGRAM_ID,
  IDENTITY_VERIFIER: IDENTITY_VERIFIER_PROGRAM_ID,
  COMPLIANCE_HOOK_REFACTOR: COMPLIANCE_HOOK_REFACTOR_PROGRAM_ID,
  COMPLIANCE_AGGREGATOR: COMPLIANCE_AGGREGATOR_PROGRAM_ID,
  COMPLIANCE_ORACLE: COMPLIANCE_ORACLE_PROGRAM_ID,
  CREDENTIAL_ISSUER: CREDENTIAL_ISSUER_PROGRAM_ID,
  PYTH_MOCK: PYTH_MOCK_PROGRAM_ID,
  RESERVE_ORACLE: RESERVE_ORACLE_PROGRAM_ID,
  AEGIS_IBC_RECEIVER: AEGIS_IBC_RECEIVER_PROGRAM_ID,
  PROOF_OF_RESERVES: PROOF_OF_RESERVES_PROGRAM_ID,
} as const;
