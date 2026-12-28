/**
 * Instruction Discriminators - Single Source of Truth
 *
 * All discriminators are derived from Anchor IDLs using sha256(instruction_name) first 8 bytes.
 * Anchor uses snake_case for instruction names.
 *
 * This file unifies the discriminator definitions between client.ts and types.ts
 * to avoid duplication and ensure consistency.
 *
 * Note: Legacy programs (Solana RWA, Identity Registry) have been replaced by
 * refactored programs (Token Manager, Identity Verifier) since FASE 5.
 */

// ============================================================================
// Compliance Aggregator Program discriminators
// ============================================================================

export const COMPLIANCE_AGGREGATOR_DISCRIMINATORS = {
  initialize: [175, 175, 109, 31, 13, 152, 155, 237] as number[],
  add_module: [81, 183, 101, 212, 17, 241, 122, 204] as number[],
  add_module_to_existing: [203, 126, 130, 90, 26, 18, 76, 11] as number[],
  can_transfer: [233, 153, 157, 96, 140, 58, 200, 137] as number[],
  get_module_count: [208, 166, 2, 246, 185, 112, 23, 15] as number[],
  get_modules: [134, 121, 45, 135, 3, 24, 47, 199] as number[],
  get_state: [45, 27, 40, 94, 135, 141, 130, 172] as number[],
  remove_module: [115, 146, 208, 15, 125, 73, 88, 161] as number[],
  rebalance_modules: [56, 55, 46, 23, 128, 216, 111, 201] as number[],
} as const;

// ============================================================================
// Account Discriminators (from IDLs)
// ============================================================================

export const ACCOUNT_DISCRIMINATORS = {
  // Compliance Aggregator accounts
  complianceAggregator: {
    ComplianceAggregatorState: [150, 198, 94, 35, 222, 80, 225, 150] as number[],
    TokenComplianceAccount: [47, 104, 232, 130, 84, 184, 101, 97] as number[],
  },
} as const;
