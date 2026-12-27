/**
 * Anchor Client for Identity Verifier Program
 * 
 * Fase 4 — Migration from Legacy Identity Registry
 * Reemplaza: programs/identity-registry (legacy, PII storage)
 * Implementa: Zero-PII Merkle proof verification
 */

'use client';

import { PublicKey, Signer, Transaction } from '@solana/web3.js';
import { Program, AnchorProvider } from '@coral-xyz/anchor';
import { PROGRAM_IDS } from '@/config/solana';

/**
 * Identity Verifier Program ID - extracted from config (single source of truth)
 */
export const IDENTITY_VERIFIER_PROGRAM_ID = PROGRAM_IDS.localnet.identityVerifier;

/**
 * Initialize Identity Verifier Program instance
 */
export async function getIdentityVerifierProgram(
  provider: AnchorProvider
): Promise<Program<any>> {
  return await Program.at(IDENTITY_VERIFIER_PROGRAM_ID, provider) as Program<any>;
}

/**
 * Update the Merkle root for identity verification
 */
export async function updateRoot(
  program: Program<any>,
  root: string,
  authority: Signer
): Promise<Transaction> {
  const tx = await program.methods
    .updateRoot(root)
    .transaction();
  
  tx.recentBlockhash = (await program.provider.connection.getLatestBlockhash()).blockhash;
  tx.feePayer = authority.publicKey;
  
  return tx;
}

/**
 * Verify a Merkle proof for identity verification
 */
export async function verifyProof(
  program: Program<any>,
  leaf: string,
  proof: string[],
  index: bigint,
  root: string,
  signer: Signer
): Promise<Transaction> {
  const tx = await program.methods
    .verifyProof(leaf, proof, index, root)
    .transaction();
  
  tx.recentBlockhash = (await program.provider.connection.getLatestBlockhash()).blockhash;
  tx.feePayer = signer.publicKey;
  
  return tx;
}

/**
 * Get the current Merkle root
 * This is a placeholder - will need actual account fetching once IDL is available
 */
export async function getRoot(
  program: Program<any>,
  state: PublicKey
): Promise<string> {
  // TODO: Fetch actual MerkleRootAccount
  return '0x' + '00'.repeat(32);
}

/**
 * Check if an identity is registered (via Merkle proof)
 * This is a mock - will need actual verification logic once IDL is available
 */
export async function isRegistered(
  program: Program<any>,
  leaf: string,
  proof: string[],
  index: bigint,
  root: string
): Promise<boolean> {
  try {
    // Mock verification for development
    await program.methods.verifyProof(leaf, proof, index, root).rpc();
    return true;
  } catch (error) {
    return false;
  }
}

/**
 * Generate a Merkle proof from an off-chain service (Cosmos relayer)
 * This should be called from an API endpoint that connects to the off-chain service
 */
export async function generateMerkleProof(walletAddress: string): Promise<{
  leaf: string;
  proof: string[];
  index: bigint;
}> {
  // TODO: Implement API call to Cosmos relayer
  // For now, return mock data
  const leaf = Buffer.alloc(32);
  leaf.fill(0);
  
  return {
    leaf: '0x' + leaf.toString('hex'),
    proof: [],
    index: BigInt(0),
  };
}

/**
 * Extract Program ID from environment or use default
 */
export function getProgramId(network: 'localnet' | 'devnet' | 'mainnet'): PublicKey {
  const ids = PROGRAM_IDS[network];
  return ids.identityVerifier;
}
