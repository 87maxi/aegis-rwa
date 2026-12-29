/**
 * identity_verifier Instructions
 * Generated from: target/idl/identity_verifier.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = '95g7xXp68ZC5bH4PBLyfTwP5HxjanuTYYEX17mgv8ywc';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['updateRoot', 'verifyProof', 'getRoot', 'isRegistered'];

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

