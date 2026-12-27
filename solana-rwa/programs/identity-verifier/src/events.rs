//! Identity Verifier - Events
//!
//! Event definitions for off-chain tracking

use anchor_lang::prelude::*;

/// Emitted when the Merkle root is updated
#[event]
pub struct MerkleRootUpdated {
    /// The old root value
    pub old_root: [u8; 32],
    /// The new root value
    pub new_root: [u8; 32],
    /// The authority that updated the root
    pub updated_by: Pubkey,
    /// Timestamp of the update
    pub updated_at: i64,
}

/// Emitted when a proof is verified successfully
#[event]
pub struct ProofVerified {
    /// The wallet identifier (computed root)
    pub wallet: [u8; 32],
    /// Length of the proof provided
    pub proof_length: u8,
    /// The expected Merkle root
    pub merkle_root: [u8; 32],
    /// Timestamp of verification
    pub verified_at: i64,
}

/// Emitted when a proof verification fails
#[event]
pub struct ProofRejected {
    /// The wallet identifier (computed root)
    pub wallet: [u8; 32],
    /// Length of the proof provided
    pub proof_length: u8,
    /// The expected Merkle root
    pub expected_root: [u8; 32],
    /// The computed root from the proof
    pub computed_root: [u8; 32],
    /// Timestamp of rejection
    pub rejected_at: i64,
}
