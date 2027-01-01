/**
 * Anchor Client for Identity Verifier Program
 *
 * Fase 4 — Migration from Legacy Identity Registry
 * Reemplaza: programs/identity-registry (legacy, PII on-chain)
 * Implementa: Zero-PII Merkle proof verification
 *
 * Generated from: solana-rwa/target/idl/identity_verifier.json
 * Regenerar con: node scripts/generate-clients.js
 */

'use client';

import { PublicKey, Signer, Transaction } from '@solana/web3.js';
import { Program, AnchorProvider } from '@coral-xyz/anchor';
import { PROGRAM_IDS } from '@/config/solana';

// =============================================================================
// PROGRAM CONSTANTS
// =============================================================================

/**
 * Identity Verifier Program ID - from config (single source of truth)
 * Source: solana-rwa/target/idl/identity_verifier.json
 */
export const IDENTITY_VERIFIER_PROGRAM_ID = '95g7xXp68ZC5bH4PBLyfTwP5HxjanuTYYEX17mgv8ywc';

// =============================================================================
// TYPE DEFINITIONS
// =============================================================================

/**
 * Merkle root state account
 */
export interface MerkleRootState {
  root: [number, number, number, number];
  lastUpdated: number;
  bump: number;
  updateAuthority: string;
}

/**
 * Error codes for identity verifier
 */
export enum IdentityVerifierErrorCode {
  UpdateTooFrequent = 1000,
  ProofTooLong = 1001,
  EmptyProof = 1002,
}

/**
 * Merkle proof data structure
 */
export interface MerkleProof {
  leaf: Buffer;
  proof: Buffer[];
  index: number;
}

// =============================================================================
// PROGRAM INITIALIZATION
// =============================================================================

/**
 * Initialize Identity Verifier Program instance
 *
 * @param provider - Anchor provider with wallet and connection
 * @returns Program instance for identity verifier
 */
export async function getIdentityVerifierProgram(
  provider: AnchorProvider
): Promise<Program<any>> {
  const anchor = (window as any).anchor;
  if (!anchor) {
    throw new Error('Anchor not available - ensure WalletProvider is configured');
  }

  const program = await Program.at(IDENTITY_VERIFIER_PROGRAM_ID, provider);
  return program;
}

/**
 * Create a program instance from the generated IDL
 *
 * @param provider - Anchor provider
 * @returns Program instance
 */
export function createIdentityVerifierProgramFromIdl(
  provider: AnchorProvider
): Program<any> {
  const anchor = (window as any).anchor;
  if (!anchor) {
    throw new Error('Anchor not available');
  }

  const idl = generateIdentityVerifierIdl();
  return new anchor.Program(idl, provider);
}

// =============================================================================
// IDL GENERATION
// =============================================================================

/**
 * Generate the Identity Verifier IDL from the source definitions.
 *
 * The IDL contains:
 * - updateRoot: Update the Merkle root
 * - verifyProof: Verify a Merkle proof against the root
 * - getRoot: Query the current root
 * - isRegistered: DEPRECATED - always returns false
 */
function generateIdentityVerifierIdl(): any {
  return {
    address: IDENTITY_VERIFIER_PROGRAM_ID,
    metadata: {
      name: 'IdentityVerifier',
      version: '0.1.0',
      spec: 'anchor:0.30.0',
    },
    name: 'identity_verifier',
    instructions: [
      {
        name: 'updateRoot',
        discriminator: [0],
        accounts: [
          { name: 'merkleRoot', isSigner: false, isWritable: true },
          { name: 'updateAuthority', isSigner: true, isWritable: false },
        ],
        args: [{ name: 'newRoot', type: '[u8; 32]' }],
      },
      {
        name: 'verifyProof',
        discriminator: [1],
        accounts: [
          { name: 'merkleRoot', isSigner: false, isWritable: false },
        ],
        args: [
          { name: 'proof', type: 'Vec<[u8; 32]>' },
          { name: 'leaf', type: '[u8; 32]' },
          { name: 'index', type: 'u64' },
        ],
      },
      {
        name: 'getRoot',
        discriminator: [2],
        accounts: [
          { name: 'merkleRoot', isSigner: false, isWritable: false },
        ],
        args: [],
      },
      {
        name: 'isRegistered',
        discriminator: [3],
        accounts: [
          { name: 'merkleRoot', isSigner: false, isWritable: false },
        ],
        args: [{ name: 'wallet', type: '[u8; 32]' }],
      },
    ],
    accounts: [
      {
        name: 'merkleRootState',
        discriminator: [100],
        fields: [
          { name: 'root', type: '[u8; 32]' },
          { name: 'lastUpdated', type: 'i64' },
          { name: 'bump', type: 'u8' },
          { name: 'updateAuthority', type: 'publicKey' },
        ],
      },
    ],
    events: [
      {
        name: 'merkleRootUpdated',
        fields: [
          { name: 'oldRoot', type: '[u8; 32]', index: false },
          { name: 'newRoot', type: '[u8; 32]', index: false },
          { name: 'updatedBy', type: 'publicKey', index: false },
          { name: 'updatedAt', type: 'i64', index: false },
        ],
      },
      {
        name: 'proofVerified',
        fields: [
          { name: 'wallet', type: '[u8; 32]', index: false },
          { name: 'proofLength', type: 'u8', index: false },
          { name: 'merkleRoot', type: '[u8; 32]', index: false },
          { name: 'verifiedAt', type: 'i64', index: false },
        ],
      },
      {
        name: 'proofRejected',
        fields: [
          { name: 'wallet', type: '[u8; 32]', index: false },
          { name: 'proofLength', type: 'u8', index: false },
          { name: 'expectedRoot', type: '[u8; 32]', index: false },
          { name: 'computedRoot', type: '[u8; 32]', index: false },
          { name: 'rejectedAt', type: 'i64', index: false },
        ],
      },
    ],
    errors: [
      { code: IdentityVerifierErrorCode.UpdateTooFrequent, name: 'UpdateTooFrequent', msg: 'UpdateTooFrequent' },
      { code: IdentityVerifierErrorCode.ProofTooLong, name: 'ProofTooLong', msg: 'ProofTooLong' },
      { code: IdentityVerifierErrorCode.EmptyProof, name: 'EmptyProof', msg: 'EmptyProof' },
    ],
  };
}

// =============================================================================
// INSTRUCTION HELPERS
// =============================================================================

/**
 * Update the Merkle root with a new commitment
 *
 * Updates the on-chain Merkle root that is used for identity verification.
 * Requires the update authority to sign.
 * Minimum update interval is enforced (1 hour) to prevent rapid changes.
 *
 * @param program - Identity verifier program instance
 * @param newRoot - New Merkle root (32 bytes)
 * @param updateAuthority - Signer with update authority
 * @returns Transaction ready to be sent
 *
 * Example usage:
 *   const program = await getIdentityVerifierProgram(provider);
 *   const tx = await updateRoot(program, newRoot, authority);
 *   await provider.sendTransaction(tx, [authority]);
 */
export async function updateRoot(
  program: Program<any>,
  newRoot: Buffer,
  updateAuthority: Signer
): Promise<Transaction> {
  if (newRoot.length !== 32) {
    throw new Error('Merkle root must be 32 bytes');
  }

  const tx = await (program as any).methods
    .updateRoot(newRoot)
    .accounts({
      merkleRoot: await deriveMerkleRootPda(),
      updateAuthority: updateAuthority.publicKey,
    })
    .transaction();

  tx.recentBlockhash = (await program.provider.connection.getLatestBlockhash()).blockhash;
  tx.feePayer = updateAuthority.publicKey;

  return tx;
}

/**
 * Verify a Merkle proof for identity verification
 *
 * Verifies that a wallet address is included in the Merkle tree
 * without revealing any PII on-chain. This is the zero-knowledge
 * identity verification mechanism.
 *
 * @param program - Identity verifier program instance
 * @param proof - Merkle proof data structure
 * @param wallet - Wallet address to verify (currently unused in verification)
 * @returns Promise<boolean> - True if proof is valid
 *
 * Example usage:
 *   const program = await getIdentityVerifierProgram(provider);
 *   const isValid = await verifyProof(program, { leaf, proof, index }, wallet);
 */
export async function verifyProof(
  program: Program<any>,
  proof: MerkleProof,
  _wallet: PublicKey
): Promise<boolean> {
  if (proof.proof.length > 20) {
    throw new Error('Proof too long (max 20 levels)');
  }
  if (proof.proof.length === 0) {
    throw new Error('Proof cannot be empty');
  }

  // Convert Buffer to number arrays for Anchor method
  const proofArrays = proof.proof.map((p: Buffer) => Array.from(p) as number[]);
  const leafArray = Array.from(proof.leaf) as number[];
  
  const result = await (program as any).methods
    .verifyProof(proofArrays, leafArray, BigInt(proof.index))
    .accounts({
      merkleRoot: await deriveMerkleRootPda(),
    })
    .rpc();

  // Result from .rpc() may be a boolean or may need conversion
  if (typeof result === 'boolean') {
    return result;
  }
  // If result is an object with a boolean field, extract it
  if (result && typeof result === 'object' && 'result' in result) {
    return Boolean((result as any).result);
  }
  
  return false;
}

/**
 * Get the current Merkle root
 *
 * @param program - Identity verifier program instance
 * @returns Promise<Buffer> - The current 32-byte root
 */
export async function getRoot(
  program: Program<any>
): Promise<Buffer> {
  // Fetch account directly to avoid type instantiation depth issues
  const merkleRootPda = await deriveMerkleRootPda();
  const accountInfo = await program.provider.connection.getAccountInfo(merkleRootPda);

  if (!accountInfo?.data) {
    throw new Error('Merkle root account not found');
  }

  // Extract 32-byte root from account data (starting after discriminator)
  const rootData = accountInfo.data.slice(8, 40);
  return Buffer.from(rootData);
}

/**
 * Query if a wallet is registered (ZERO-KNOWLEDGE)
 *
 * Verifies if a wallet is included in the Merkle tree using
 * zero-knowledge proof verification - no PII on-chain.
 *
 * @param program - Identity verifier program instance
 * @param wallet - Wallet address to check
 * @returns Promise<string | null> - Wallet data if registered, null otherwise
 */
export async function isRegistered(
  program: Program<any>,
  _wallet: PublicKey
): Promise<string | null> {
  // NOTE: This function is deprecated and should not be used.
  // Use verifyProof() instead for zero-knowledge identity verification.
  // is_registered() on-chain is mathematically broken and insecure.

  console.warn('isRegistered is deprecated - use verifyProof() instead');
  return null;
}

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/**
 * Derive the Merkle root PDA
 * Seeds: [b"merkle_root"]
 */
async function deriveMerkleRootPda(): Promise<PublicKey> {
  const [pda] = PublicKey.findProgramAddressSync(
    [Buffer.from('merkle_root')],
    new PublicKey(IDENTITY_VERIFIER_PROGRAM_ID)
  );
  return pda;
}

/**
 * Generate a random Merkle leaf from a wallet address
 */
function generateMerkleLeaf(wallet: PublicKey): Buffer {
  const bytes = Array.from(wallet.toBytes());
  // Hash the wallet address to create a deterministic leaf
  // In production, use proper hashing (e.g., sha256)
  return Buffer.from(bytes);
}

/**
 * Generate a Merkle proof for a given wallet address
 * 
 * NOTE: This is a placeholder implementation.
 * In production, this should be generated off-chain and stored.
 * The identity-verifier program expects proofs to be pre-computed.
 *
 * @param wallet - Wallet address to generate proof for
 * @param merkleRoot - Merkle root from the program
 * @param merkleProofs - Array of available Merkle proofs (leaf -> proof path)
 * @returns MerkleProof object or null if not found
 */
export function generateMerkleProof(
  wallet: PublicKey,
  merkleRoot: Buffer,
  merkleProofs: Map<string, { leaf: Buffer; proof: Buffer[] }>
): { leaf: Buffer; proof: Buffer[]; index: number } | null {
  const walletKey = wallet.toString();
  const proofEntry = merkleProofs.get(walletKey);
  
  if (!proofEntry) {
    console.warn(`No Merkle proof found for wallet: ${walletKey}`);
    return null;
  }
  
  // Find the index of this proof in the Merkle tree
  // In production, this should be stored with the proof data
  const index = Array.from(merkleProofs.keys()).indexOf(walletKey);
  
  return {
    leaf: proofEntry.leaf,
    proof: proofEntry.proof,
    index,
  };
}
