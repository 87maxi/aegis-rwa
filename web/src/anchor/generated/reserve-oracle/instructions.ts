/**
 * reserve_oracle Instructions
 * Generated from: target/idl/reserve_oracle.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = '66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['initialize', 'submitProof', 'verifyProof'];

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

