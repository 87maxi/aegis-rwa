/**
 * proof_of_reserves Instructions
 * Generated from: target/idl/proof_of_reserves.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = 'F7x8L9mPqJ8nV3wH4fG0bR2cT7yL5uN9sD3aF6hM0xWz';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['initialize', 'submitAttestation', 'approveAttestation', 'getHealthRatio'];

/**
 * Build an instruction (simplified - use IDL for proper construction)
 */
export function buildInstruction(
  instruction: string,
  accounts: Record<string, PublicKey>,
  data: Uint8Array = new Uint8Array()
): {
  programId: string;
  keys: Array<{ pubkey: PublicKey; isSigner: boolean; isWritable: boolean }>;
  data: Uint8Array;
} {
  return {
    programId: PROGRAM_ID,
    keys: Object.entries(accounts).map(([name, pubkey]) => ({
      pubkey,
      isSigner: false,
      isWritable: false
    })),
    data
  };
}

