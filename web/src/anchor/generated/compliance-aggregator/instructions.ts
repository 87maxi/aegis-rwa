/**
 * compliance_aggregator Instructions
 * Generated from: target/idl/compliance_aggregator.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = 'FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['initialize', 'addModule', 'removeModule', 'rebalanceModules', 'getState'];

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

