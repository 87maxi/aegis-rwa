//! Identity Verifier - Utility Functions
//!
//! Merkle tree computation and verification utilities

use anchor_lang::prelude::*;
use sha2::{Digest, Sha256};
use crate::errors::ErrorCode;
use crate::MAX_PROOF_DEPTH;
use anchor_lang::prelude::require;

/// Compute a SHA-256 hash
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// Compute a hash of two 32-byte values (for internal nodes)
pub fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

/// Compute the Merkle root from a leaf, proof, and index
///
/// This function reconstructs the Merkle root by walking up the tree
/// from the leaf to the root, combining with sibling hashes along the way.
///
/// # Arguments
/// * `leaf` - The leaf value (wallet address, 32 bytes)
/// * `proof` - Array of sibling hashes
/// * `index` - Position of the leaf in the tree (0-based)
///
/// # Returns
/// The computed Merkle root, or an error if the proof is invalid
///
/// # Algorithm
/// 1. Start with the leaf as current hash
/// 2. For each proof element:
///    - If bit n of index is 0, combine as: hash(current, sibling)
///    - If bit n of index is 1, combine as: hash(sibling, current)
/// 3. Final value is the root
pub fn compute_merkle_root(
    leaf: &[u8; 32],
    proof: &[[u8; 32]],
    index: u64,
) -> Result<[u8; 32]> {
    require!(!proof.is_empty(), ErrorCode::EmptyProof);
    require!(
        proof.len() <= MAX_PROOF_DEPTH,
        ErrorCode::ProofTooLong
    );

    let mut current = *leaf;

    for (i, sibling) in proof.iter().enumerate() {
        // Check if the current bit of index is set
        let bit = (index >> i) & 1;

        if bit == 0 {
            // Left child: current is left, sibling is right
            current = hash_pair(&current, sibling);
        } else {
            // Right child: sibling is left, current is right
            current = hash_pair(sibling, &current);
        }
    }

    Ok(current)
}

/// Verify a Merkle proof without anchoring
///
/// This is useful for off-chain verification or debugging
pub fn verify_merkle_proof(
    leaf: &[u8; 32],
    proof: &[[u8; 32]],
    index: u64,
    expected_root: &[u8; 32],
) -> bool {
    let computed_root = compute_merkle_root(leaf, proof, index).unwrap_or([0u8; 32]);
    computed_root == *expected_root
}

/// Generate a simple test Merkle tree (for testing only)
#[cfg(test)]
pub mod test_utils {
    use super::{hash_pair, sha256};
    use anchor_lang::prelude::require;

    /// Create a 2-leaf Merkle tree and return the proof for the first leaf
    pub fn create_two_leaf_proof() -> ([u8; 32], Vec<[u8; 32]>) {
        // Two leaves: [0] and [1] (32 bytes each)
        let leaf0 = [0u8; 32];
        let leaf1 = [1u8; 32];

        // Root = hash(leaf0, leaf1)
        let root = hash_pair(&leaf0, &leaf1);

        // Proof for leaf0 is just leaf1
        let proof = vec![leaf1];

        (root, proof)
    }

    /// Create a 4-leaf Merkle tree
    pub fn create_four_leaf_proof(leaf_index: usize) -> ([u8; 32], Vec<[u8; 32]>) {
        // Manual bounds check (require! macro doesn't work with string messages in test context)
        if leaf_index >= 4 {
            panic!("Leaf index out of bounds: {}", leaf_index);
        }

        // Four leaves
        let leaves: Vec<[u8; 32]> = (0..4)
            .map(|i| [i as u8; 32])
            .collect();

        // First level: hash pairs
        let level1: Vec<[u8; 32]> = vec![
            hash_pair(&leaves[0], &leaves[1]),
            hash_pair(&leaves[2], &leaves[3]),
        ];

        // Root: hash of level1
        let root = hash_pair(&level1[0], &level1[1]);

        // Generate proof for selected leaf
        let proof = generate_proof(&leaves, leaf_index, &level1);

        (root, proof)
    }

    fn generate_proof(leaves: &Vec<[u8; 32]>, index: usize, level1: &Vec<[u8; 32]>) -> Vec<[u8; 32]> {
        let mut proof = Vec::new();

        // For a 4-leaf tree, we need:
        // 1. The sibling leaf at the same level
        // 2. The sibling at level1 (hash of the other pair)
        
        // Add sibling leaf from leaves
        if index % 2 == 0 {
            // Even index: sibling is index + 1
            proof.push(leaves[index + 1]);
        } else {
            // Odd index: sibling is index - 1
            proof.push(leaves[index - 1]);
        }

        // Add sibling from level1
        // The sibling is the level1 node that contains the other pair
        if index < 2 {
            // Leaf 0 or 1: sibling is level1[1] (the other pair)
            proof.push(level1[1]);
        } else {
            // Leaf 2 or 3: sibling is level1[0] (the other pair)
            proof.push(level1[0]);
        }

        proof
    }
}
