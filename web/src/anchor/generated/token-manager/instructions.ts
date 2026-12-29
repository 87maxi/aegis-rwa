/**
 * token_manager Instructions
 * Generated from: target/idl/token_manager.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['initializeRwaMint', 'mintTokens', 'burnTokens', 'freezeAccount', 'unfreezeAccount'];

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

