//! Identity Verifier - Event Definitions
//!
//! Events emitted by the identity-verifier program

use anchor_lang::prelude::*;

/// Emitted when a Merkle root is updated
#[event]
pub struct MerkleRootUpdated {
    /// Previous Merkle root
    pub old_root: [u8; 32],
    /// New Merkle root
    pub new_root: [u8; 32],
    /// Authority who performed the update
    pub updated_by: Pubkey,
    /// Unix timestamp of update
    pub updated_at: i64,
}

/// Emitted when a proof is verified successfully
#[event]
pub struct ProofVerified {
    /// Wallet identifier (computed from proof)
    pub wallet: [u8; 32],
    /// Length of the proof (number of siblings)
    pub proof_length: u8,
    /// Current Merkle root on-chain
    pub merkle_root: [u8; 32],
    /// Unix timestamp of verification
    pub verified_at: i64,
}

/// Emitted when a proof verification fails
#[event]
pub struct ProofRejected {
    /// Wallet identifier (computed from proof)
    pub wallet: [u8; 32],
    /// Length of the proof
    pub proof_length: u8,
    /// Expected root on-chain
    pub expected_root: [u8; 32],
    /// Root computed from proof
    pub computed_root: [u8; 32],
    /// Unix timestamp of rejection
    pub rejected_at: i64,
}
