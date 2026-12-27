//! Identity Verifier Program
//!
//! Stateless identity verification using Merkle proofs.
//! This program allows verification that a wallet belongs to a set of approved identities
//! without revealing any personal information (PII) on-chain.
//!
//! # Architecture
//!
//! - **Cosmos** maintains the full identity registry with PII
//! - **Relayer** updates the Merkle root on Solana when identities change
//! - **Wallets** generate Merkle proofs off-chain to prove membership
//! - **Solana** verifies proofs without knowing personal data
//!
//! # Compliance
//!
//! This design ensures GDPR/ADR-009 compliance by:
//! - Never storing PII on-chain
//! - Only storing a cryptographic commitment (Merkle root)
//! - Using zero-knowledge proofs (Merkle proofs) for verification
//!
//! # Security
//!
//! - Merkle root only updated by authorized relayer
//! - SHA-256 based Merkle tree (20+ depth, supporting 1M+ identities)
//! - Proof verification constrained to <20,000 CU

#![allow(clippy::arithmetic_side_effects)]

pub mod contexts;
pub mod errors;
pub mod events;
pub mod utils;

#[cfg(test)]
mod tests;

pub use contexts::{GetRoot, IsRegistered, UpdateRoot, VerifyProof};
pub use errors::ErrorCode;
pub use events::{MerkleRootUpdated, ProofRejected, ProofVerified};

use anchor_lang::prelude::*;

declare_id!("IDENTITY_VERIFIER_PROGRAM_ID"); // To be replaced with actual ID

// =============================================================================
// CONSTANTS
// =============================================================================

/// Minimum update interval (seconds) to prevent rapid root changes
pub const MIN_UPDATE_INTERVAL: i64 = 3600; // 1 hour

/// Maximum proof depth supported (2^20 = 1,048,576 identities)
pub const MAX_PROOF_DEPTH: usize = 20;

// =============================================================================
// PROGRAM STRUCTURE
// =============================================================================

#[program]
pub mod identity_verifier {
    use super::*;

    /// Update the Merkle root
    ///
    /// Only the authorized relayer can update the root. This is typically
    /// called by a relayer service that monitors the Cosmos network for
    /// identity changes and propagates them to Solana.
    ///
    /// # Arguments
    /// * `ctx` - UpdateRoot context
    /// * `new_root` - New 32-byte Merkle root
    ///
    /// # Events
    /// - MerkleRootUpdated: Emitted on successful update
    ///
    /// # Security
    /// - Only authorized relayer can update
    /// - Minimum interval enforced to prevent spam
    pub fn update_root(ctx: Context<UpdateRoot>, new_root: [u8; 32]) -> Result<()> {
        let merkle_root = &mut ctx.accounts.merkle_root;
        let update_authority = &ctx.accounts.update_authority;

        // Enforce minimum update interval
        let current_time = Clock::get()?.unix_timestamp;
        let time_since_last_update = current_time - merkle_root.last_updated;
        require!(
            time_since_last_update >= MIN_UPDATE_INTERVAL,
            ErrorCode::UpdateTooFrequent
        );

        let old_root = merkle_root.root;

        // Update the root
        merkle_root.root = new_root;
        merkle_root.last_updated = current_time;

        // Emit event
        emit!(MerkleRootUpdated {
            old_root,
            new_root,
            updated_by: update_authority.key(),
            updated_at: current_time,
        });

        msg!("✅ Merkle root updated from {} to {}", 
             hex::encode(old_root), hex::encode(new_root));

        Ok(())
    }

    /// Verify a Merkle proof for a wallet
    ///
    /// Verifies that a wallet address belongs to the set of approved identities
    /// by checking if the provided proof correctly reconstructs the current Merkle root.
    ///
    /// # Arguments
    /// * `ctx` - VerifyProof context
    /// * `proof` - Array of hash values (siblings on the path to the leaf)
    /// * `leaf` - The wallet address (encoded as 32 bytes)
    /// * `index` - The position of the leaf in the tree
    ///
    /// # Returns
    /// True if the proof is valid, false otherwise
    ///
    /// # Events
    /// - ProofVerified: Emitted when proof is valid
    /// - ProofRejected: Emitted when proof is invalid
    ///
    /// # Security
    /// - SHA-256 hash function for Merkle tree
    /// - Proof length validated against MAX_PROOF_DEPTH
    /// - Computes hash recursively from leaf to root
    pub fn verify_proof(
        ctx: Context<VerifyProof>,
        proof: Vec<[u8; 32]>,
        leaf: [u8; 32],
        index: u64,
    ) -> Result<bool> {
        let merkle_root = &ctx.accounts.merkle_root;

        // Validate proof depth
        require!(
            proof.len() <= MAX_PROOF_DEPTH,
            ErrorCode::ProofTooLong
        );
        require!(
            proof.len() > 0,
            ErrorCode::EmptyProof
        );

        // Compute the reconstructed root
        let computed_root = utils::compute_merkle_root(&leaf, &proof, index)?;

        // Compare with stored root
        let is_valid = computed_root == merkle_root.root;

        if is_valid {
            emit!(ProofVerified {
                wallet: computed_root, // Use computed root as identifier
                proof_length: proof.len() as u8,
                merkle_root: merkle_root.root,
                verified_at: Clock::get()?.unix_timestamp,
            });

            msg!("✅ Proof verified for wallet");
        } else {
            emit!(ProofRejected {
                wallet: computed_root,
                proof_length: proof.len() as u8,
                expected_root: merkle_root.root,
                computed_root,
                rejected_at: Clock::get()?.unix_timestamp,
            });

            msg!("❌ Proof verification failed");
        }

        Ok(is_valid)
    }

    /// Query the current Merkle root
    ///
    /// # Arguments
    /// * `ctx` - GetRoot context
    ///
    /// # Returns
    /// Current Merkle root
    pub fn get_root(ctx: Context<GetRoot>) -> Result<[u8; 32]> {
        let merkle_root = &ctx.accounts.merkle_root;
        Ok(merkle_root.root)
    }

    /// Query if a wallet is registered (convenience function)
    ///
    /// This is a helper that attempts verification with an empty proof
    /// (only works for root == leaf case)
    ///
    /// # Arguments
    /// * `ctx` - IsRegistered context
    ///
    /// # Returns
    /// True if the wallet matches the root (special case)
    pub fn is_registered(ctx: Context<IsRegistered>, wallet: [u8; 32]) -> Result<bool> {
        let merkle_root = &ctx.accounts.merkle_root;
        Ok(wallet == merkle_root.root)
    }
}

// =============================================================================
// HELPER MODULES
// =============================================================================

/// Utility functions for Merkle tree operations
pub mod merkle_utils {
    use super::*;
    use sha2::{Digest, Sha256};

    /// Compute a SHA-256 hash of two 32-byte values
    pub fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(left);
        hasher.update(right);
        hasher.finalize().into()
    }

    /// Compute a SHA-256 hash of a single 32-byte value
    pub fn hash_single(data: &[u8; 32]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hasher.finalize().into()
    }
}

// =============================================================================
// EXTERNAL EXPORTS
// =============================================================================

pub use merkle_utils::{hash_pair, hash_single};
