/**
 * pyth_mock Instructions
 * Generated from: target/idl/pyth_mock.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = '5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['initialize', 'updatePrice', 'getPrice'];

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

