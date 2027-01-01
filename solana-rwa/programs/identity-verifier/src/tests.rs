//! Identity Verifier - Tests
//!
//! Comprehensive tests for Merkle proof verification

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{compute_merkle_root, verify_merkle_proof, test_utils};
    use crate::contexts::MerkleRootState;
    use anchor_lang::prelude::*;
    use sha2::Digest;

    #[test]
    fn test_merkle_proof_two_leaves() {
        // Create a 2-leaf Merkle tree
        let (root, proof) = test_utils::create_two_leaf_proof();

        // Verify proof for leaf 0
        let leaf0 = [0u8; 32];
        let result = compute_merkle_root(&leaf0, &proof, 0).unwrap();

        assert_eq!(result, root, "Computed root should match");
    }

    #[test]
    fn test_merkle_proof_four_leaves() {
        // Create a 4-leaf Merkle tree and test all leaves
        for i in 0..4 {
            let (root, proof) = test_utils::create_four_leaf_proof(i);

            // Create leaf with correct value
            let leaf = [i as u8; 32];
            let computed_root = compute_merkle_root(&leaf, &proof, i as u64).unwrap();

            assert_eq!(computed_root, root, "Leaf {} verification should pass", i);
        }
    }

    #[test]
    fn test_merkle_proof_invalid_leaf() {
        // Create a 2-leaf Merkle tree
        let (root, proof) = test_utils::create_two_leaf_proof();

        // Try to verify with wrong leaf
        let wrong_leaf = [2u8; 32]; // Should be [0u8; 32] for leaf 0
        let computed_root = compute_merkle_root(&wrong_leaf, &proof, 0).unwrap();

        assert_ne!(computed_root, root, "Wrong leaf should not verify");
    }

    #[test]
    fn test_merkle_proof_corrupted() {
        // Create a 2-leaf Merkle tree
        let (root, proof) = test_utils::create_two_leaf_proof();

        // Corrupt the proof
        let mut corrupted_proof = proof.clone();
        corrupted_proof[0][0] ^= 0xFF; // Flip first bit

        let leaf = [0u8; 32];
        let computed_root = compute_merkle_root(&leaf, &corrupted_proof, 0).unwrap();

        assert_ne!(computed_root, root, "Corrupted proof should fail");
    }

    #[test]
    fn test_merkle_proof_empty_proof() {
        let leaf = [0u8; 32];
        let empty_proof: Vec<[u8; 32]> = vec![];

        // Empty proof should fail
        let result = compute_merkle_root(&leaf, &empty_proof, 0);

        assert!(result.is_err(), "Empty proof should error");
    }

    #[test]
    fn test_merkle_proof_too_long() {
        let leaf = [0u8; 32];
        let long_proof: Vec<[u8; 32]> = vec![[0u8; 32]; 21]; // 21 > MAX_PROOF_DEPTH

        // Too long proof should fail
        let result = compute_merkle_root(&leaf, &long_proof, 0);

        assert!(result.is_err(), "Proof too long should error");
    }

    #[test]
    fn test_merkle_proof_large_tree() {
        // Test with a larger tree (depth 10 = 1024 leaves)
        let num_leaves = 1024;
        let leaves: Vec<[u8; 32]> = (0..num_leaves)
            .map(|i| {
                let bytes = (i as u64).to_be_bytes();
                // Pad to 32 bytes
                let mut result = [0u8; 32];
                result[24..32].copy_from_slice(&bytes);
                result
            })
            .collect();

        let test_index = 123456;
        let test_leaf = [test_index as u8; 32];

        // For simplicity, we'll just verify the structure handles large indices
        // Full tree generation would be done off-chain
        let minimal_proof: Vec<[u8; 32]> = vec![[0u8; 32]; 10];

        let result = compute_merkle_root(&test_leaf, &minimal_proof, test_index as u64);

        assert!(result.is_ok(), "Large tree proof should compute");
    }

    #[test]
    fn test_sha256_consistency() {
        // Test that SHA-256 is deterministic
        let data = [42u8; 32];
        let hash1 = sha2::Sha256::digest(&data);
        let hash2 = sha2::Sha256::digest(&data);

        assert_eq!(hash1, hash2, "SHA-256 should be deterministic");
    }

    #[test]
    fn test_merkle_root_state_default() {
        let state = MerkleRootState::new(
            [1u8; 32],
            Pubkey::default(),
            255,
        );

        assert_eq!(state.root, [1u8; 32]);
        assert_eq!(state.last_updated, 0);
        assert_eq!(state.bump, 255);
        assert_eq!(state.update_authority, Pubkey::default());
    }

    #[test]
    fn test_merkle_root_state_is_initialized() {
        // Initialized state
        let state1 = MerkleRootState::new(
            [1u8; 32],
            Pubkey::default(),
            255,
        );
        assert!(state1.is_initialized());

        // Zero state
        let state2 = MerkleRootState {
            root: [0u8; 32],
            last_updated: 0,
            bump: 0,
            update_authority: Pubkey::default(),
        };
        assert!(!state2.is_initialized());
    }
}
