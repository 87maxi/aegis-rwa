/**
 * compliance_oracle Instructions
 * Generated from: target/idl/compliance_oracle.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = '2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['initialize', 'updateOfacList', 'togglePepCheck', 'getComplianceStatus'];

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

