/**
 * Anchor Clients Index
 *
 * Centralized exports for all generated Anchor clients.
 * Generated from IDLs in solana-rwa/target/idl/
 *
 * To regenerate after IDL updates:
 *   cd solana-rwa && node scripts/generate-clients.js
 */

// Program IDs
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

// Instructions
export { INSTRUCTIONS as TOKEN_MANAGER_INSTRUCTIONS } from './generated/token-manager';
export { INSTRUCTIONS as IDENTITY_VERIFIER_INSTRUCTIONS } from './generated/identity-verifier';
export { INSTRUCTIONS as COMPLIANCE_HOOK_REFACTOR_INSTRUCTIONS } from './generated/compliance-hook-refactor';

// Events
export { EVENTS as TOKEN_MANAGER_EVENTS } from './generated/token-manager';
export { EVENTS as IDENTITY_VERIFIER_EVENTS } from './generated/identity-verifier';

// Accounts
export { ACCOUNTS as TOKEN_MANAGER_ACCOUNTS } from './generated/token-manager';
export { ACCOUNTS as IDENTITY_VERIFIER_ACCOUNTS } from './generated/identity-verifier';

// Full exports for use with Anchor
export * from './generated/token-manager';
export * from './generated/identity-verifier';
export * from './generated/compliance-hook-refactor';
export * from './generated/compliance-aggregator';
export * from './generated/compliance-oracle';
export * from './generated/credential-issuer';
export * from './generated/pyth-mock';
export * from './generated/reserve-oracle';
export * from './generated/aegis-ibc-receiver';
export * from './generated/proof-of-reserves';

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
