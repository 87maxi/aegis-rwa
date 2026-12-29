/**
 * compliance_hook_refactor Instructions
 * Generated from: target/idl/compliance_hook_refactor.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = 'Byv22Re72u5XoruZkCicbPtSuBxryuBuvR7GzFLpTyb1';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['initialize', 'updateConfig', 'emergencyPause', 'emergencyUnpause'];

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

