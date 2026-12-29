/**
 * aegis_ibc_receiver Instructions
 * Generated from: target/idl/aegis_ibc_receiver.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = 'E4x5K8mPqJ7nV2wH3fG9bR1cT6yL4uN8sD2aF5hM9xWz';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = ['receiveAttestation', 'updateMerkleRoot', 'verifyPacket'];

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

