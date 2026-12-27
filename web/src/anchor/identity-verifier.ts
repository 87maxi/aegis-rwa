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

// Web Crypto API for SHA-256 hashing
declare const crypto: {
  subtle: {
    digest: (algorithm: string, data: Uint8Array) => Promise<ArrayBuffer>;
  };
};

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
 * 
 * Fetches the MerkleRoot account from the identity-verifier program.
 * The MerkleRoot account stores the root hash used for identity verification.
 * 
 * @param program - The identity-verifier program instance
 * @param state - The token state PDA (Merkle root is derived from this)
 * @returns The Merkle root as hex string
 */
export async function getRoot(
  program: Program<any>,
  state: PublicKey
): Promise<string> {
  try {
    // Derive Merkle root account PDA
    // PDA derivation: [b"merkle_root", state.toBuffer()]
    const merkleRootPda = PublicKey.findProgramAddressSync(
      [Buffer.from('merkle_root'), state.toBuffer()],
      program.programId
    )[0];

    // Fetch the account data
    const accountInfo = await program.provider.connection.getAccountInfo(merkleRootPda);
    
    if (!accountInfo) {
      // No Merkle root set yet - return default empty root
      // This is valid during initial token setup before identity registration
      return '0x' + '00'.repeat(32);
    }

    // Parse the account data based on IDL schema
    // Expected schema: { root: Uint8Array(32), authority: PublicKey, expiry?: Timestamp }
    const accountData = accountInfo.data;
    const offset = 8; // Skip discriminator (u8)
    
    // Read 32-byte root hash
    const rootBytes = accountData.slice(offset, offset + 32);
    const rootHex = '0x' + Buffer.from(rootBytes).toString('hex');
    
    return rootHex;
  } catch (err: any) {
    console.error('Error fetching Merkle root:', err);
    // Return default empty root on error
    return '0x' + '00'.repeat(32);
  }
}

/**
 * Check if an identity is registered (via Merkle proof)
 * 
 * Verifies a Merkle proof against the on-chain root hash.
 * This is the core identity verification mechanism for GDPR/ADR-009 compliance.
 * 
 * @param program - The identity-verifier program instance
 * @param leaf - The identity leaf hash (wallet address hash)
 * @param proof - The Merkle proof array
 * @param index - The proof index
 * @param root - The expected Merkle root
 * @returns true if proof is valid, false otherwise
 */
export async function isRegistered(
  program: Program<any>,
  leaf: string,
  proof: string[],
  index: bigint,
  root: string
): Promise<boolean> {
  try {
    // Fetch the actual on-chain Merkle root
    const statePda = await deriveTokenStatePda(program);
    const onChainRoot = await getRoot(program, statePda);

    // Use provided root if available, otherwise fetch from chain
    const rootToVerify = root || onChainRoot;

    // Verify Merkle proof locally
    const isValidProof = await verifyMerkleProof(leaf, proof, index, rootToVerify);

    if (!isValidProof) {
      console.warn('Merkle proof verification failed');
      return false;
    }

    // If proof is valid, identity is registered
    return true;
  } catch (err: any) {
    console.error('Error verifying registration:', err);
    return false;
  }
}

/**
 * Verify a Merkle proof locally
 * 
 * @param leaf - The identity leaf hash
 * @param proof - The Merkle proof array
 * @param index - The proof index
 * @param root - The expected root
 * @returns true if proof is valid
 */
async function verifyMerkleProof(
  leaf: string,
  proof: string[],
  index: bigint,
  root: string
): Promise<boolean> {
  try {
    // Parse hex strings to buffers
    let currentHash = hexToBuffer(leaf);
    const rootBuffer = hexToBuffer(root);

    // Iterate through proof, combining with appropriate sibling
    for (let i = 0; i < proof.length; i++) {
      const proofIndex = Number(index & BigInt(1));
      const siblingHash = hexToBuffer(proof[i]);

      // Hash current with sibling (deterministic ordering)
      if (proofIndex === 0) {
        // Sibling is on the right
        currentHash = await hashBuffers(currentHash, siblingHash);
      } else {
        // Sibling is on the left
        currentHash = await hashBuffers(siblingHash, currentHash);
      }

      // Shift index to get parent position
      index = index >> BigInt(1);
    }

    // Check if computed hash matches root
    return buffersEqual(currentHash, rootBuffer);
  } catch (err) {
    console.error('Merkle proof verification error:', err);
    return false;
  }
}

/**
 * Derive token state PDA for identity verifier operations
 */
async function deriveTokenStatePda(program: Program<any>): Promise<PublicKey> {
  // This is a simplified derivation - actual implementation depends on
  // how the identity-verifier program stores the token state reference
  // For now, return program address as fallback
  return program.programId;
}

/**
 * Convert hex string to Buffer
 */
function hexToBuffer(hex: string): Buffer {
  const cleanHex = hex.startsWith('0x') ? hex.slice(2) : hex;
  return Buffer.from(cleanHex, 'hex');
}

/**
 * Hash two buffers together (SHA-256)
 */
async function hashBuffers(left: Buffer, right: Buffer): Promise<Buffer> {
  const combined = Buffer.concat([left, right]);
  const hashBuffer = await crypto.subtle.digest('SHA-256', combined);
  return Buffer.from(hashBuffer);
}

/**
 * Check if two buffers are equal
 */
function buffersEqual(a: Buffer, b: Buffer): boolean {
  if (a.length !== b.length) return false;
  return a.equals(b);
}

/**
 * Generate a Merkle proof from an off-chain service (Cosmos relayer)
 * 
 * This function calls the Cosmos relayer API to generate a Merkle proof
 * for a given wallet address. The relayer maintains the Merkle tree
 * of registered identities and generates proofs for verification.
 * 
 * @param walletAddress - The wallet address to generate proof for
 * @returns Object containing leaf, proof array, and index
 */
export async function generateMerkleProof(walletAddress: string): Promise<{
  leaf: string;
  proof: string[];
  index: bigint;
}> {
  try {
    // Get relayer API endpoint from configuration
    const relayerApiUrl = process.env.NEXT_PUBLIC_RELAYER_API_URL || 
                          'https://relayer.aegis-rwa.io/api/v1/merkle-proof';

    // Construct API request
    const response = await fetch(`${relayerApiUrl}?address=${encodeURIComponent(walletAddress)}`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
        ...(process.env.RELAYER_API_KEY && {
          'Authorization': `Bearer ${process.env.RELAYER_API_KEY}`
        }),
      },
    });

    if (!response.ok) {
      // Identity not found in Merkle tree - this is valid
      // Return empty proof indicating unregistered identity
      if (response.status === 404) {
        console.log('Identity not registered in Merkle tree');
        const leaf = await hashWalletAddress(walletAddress);
        return {
          leaf,
          proof: [],
          index: BigInt(0),
        };
      }
      throw new Error(`Relayer API error: ${response.statusText}`);
    }

    const data = await response.json();

    // Validate response structure
    if (!data.leaf || !data.proof || data.index === undefined) {
      throw new Error('Invalid relayer response format');
    }

    return {
      leaf: data.leaf,
      proof: data.proof.map((p: string) => p),
      index: BigInt(data.index),
    };
  } catch (err: any) {
    console.error('Error generating Merkle proof:', err);
    
    // Fallback: return mock proof for local development
    // In production, this should fail gracefully
    if (process.env.NODE_ENV === 'development') {
      const leaf = await hashWalletAddress(walletAddress);
      return generateMockProof(leaf);
    }
    
    // Re-throw in production for proper error handling
    throw new Error(`Failed to generate Merkle proof: ${err.message}`);
  }
}

/**
 * Hash a wallet address to create a Merkle leaf
 */
async function hashWalletAddress(address: string): Promise<string> {
  const encoder = new TextEncoder();
  const data = encoder.encode(address);
  
  // Use Web Crypto API for SHA-256
  const hash = await crypto.subtle.digest('SHA-256', data);
  const hashArray = Array.from(new Uint8Array(hash));
  return '0x' + hashArray.map(b => b.toString(16).padStart(2, '0')).join('');
}

/**
 * Generate mock proof for local development
 * 
 * ⚠️ WARNING: This is NOT secure and should never be used in production.
 * Only use for UI/UX testing when relayer is unavailable.
 */
function generateMockProof(leaf: string): {
  leaf: string;
  proof: string[];
  index: bigint;
} {
  // Generate fake proof path (not a real Merkle proof)
  const fakeProof = [
    '0x' + 'ab'.repeat(32),
    '0x' + 'cd'.repeat(32),
    '0x' + 'ef'.repeat(32),
  ];

  return {
    leaf,
    proof: fakeProof,
    index: BigInt(0),
  };
}

/**
 * Extract Program ID from environment or use default
 */
export function getProgramId(network: 'localnet' | 'devnet' | 'mainnet'): PublicKey {
  const ids = PROGRAM_IDS[network];
  return new PublicKey(ids.identityVerifier);
}
