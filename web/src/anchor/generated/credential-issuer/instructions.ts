/**
 * credential_issuer Instructions
 * Generated from: target/idl/credential_issuer.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = '51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['initialize', 'issueCredential', 'revokeCredential', 'verifyCredential'];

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

