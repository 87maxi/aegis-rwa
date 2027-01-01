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

#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]

pub mod errors;
pub mod events;
pub mod contexts;
pub mod utils;

#[cfg(test)]
mod tests;

use anchor_lang::prelude::*;

declare_id!("GjzxDTXCmbbLENhENyrfMM1V5UHEkuPePGk1fdNkT4qB");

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

    // Re-export events for emit! macro
    pub use crate::events::{MerkleRootUpdated, ProofVerified, ProofRejected};

    /// State account storing the current Merkle root
    #[account]
    pub struct MerkleRootState {
        /// Current Merkle root (32 bytes)
        pub root: [u8; 32],
        /// Last update timestamp (Unix timestamp)
        pub last_updated: i64,
        /// PDA bump seed
        pub bump: u8,
        /// Authority authorized to update the root
        pub update_authority: Pubkey,
    }

    impl MerkleRootState {
        /// Create a new MerkleRootState
        pub fn new(root: [u8; 32], update_authority: Pubkey, bump: u8) -> Self {
            Self {
                root,
                last_updated: 0,
                bump,
                update_authority,
            }
        }

        /// Check if the state is initialized
        pub fn is_initialized(&self) -> bool {
            self.root != [0u8; 32] || self.update_authority != Pubkey::default()
        }
    }

    // ========================================================================
    // ACCOUNT CONTEXTS
    // ========================================================================

    /// Update the Merkle root context
    #[derive(Accounts)]
    pub struct UpdateRoot<'info> {
        /// Merkle root state account (will be updated)
        #[account(
            mut,
            seeds = [b"merkle_root"],
            bump,
        )]
        pub merkle_root: Account<'info, MerkleRootState>,

        /// Update authority (must sign and match stored authority)
        #[account(constraint = update_authority.key() == merkle_root.update_authority)]
        pub update_authority: Signer<'info>,
    }

    /// Verify a Merkle proof context
    #[derive(Accounts)]
    pub struct VerifyProof<'info> {
        /// Merkle root state account (read-only)
        #[account(
            seeds = [b"merkle_root"],
            bump,
        )]
        pub merkle_root: Account<'info, MerkleRootState>,
    }

    /// Get root context
    #[derive(Accounts)]
    pub struct GetRoot<'info> {
        /// Merkle root state account (read-only)
        #[account(
            seeds = [b"merkle_root"],
            bump,
        )]
        pub merkle_root: Account<'info, MerkleRootState>,
    }

    /// Is registered context
    #[derive(Accounts)]
    pub struct IsRegistered<'info> {
        /// Merkle root state account (read-only)
        #[account(
            seeds = [b"merkle_root"],
            bump,
        )]
        pub merkle_root: Account<'info, MerkleRootState>,
    }

    // ========================================================================
    // PROGRAM INSTRUCTIONS
    // ========================================================================

    /// Update the Merkle root
    pub fn update_root(ctx: Context<UpdateRoot>, new_root: [u8; 32]) -> Result<()> {
        let merkle_root = &mut ctx.accounts.merkle_root;
        let update_authority = &ctx.accounts.update_authority;

        // Enforce minimum update interval
        let current_time = Clock::get()?.unix_timestamp;
        let time_since_last_update = current_time - merkle_root.last_updated;
        require!(
            time_since_last_update >= MIN_UPDATE_INTERVAL,
            errors::ErrorCode::UpdateTooFrequent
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
            errors::ErrorCode::ProofTooLong
        );
        require!(
            proof.len() > 0,
            errors::ErrorCode::EmptyProof
        );

        // Compute the reconstructed root
        let computed_root = utils::compute_merkle_root(&leaf, &proof, index)?;

        // Compare with stored root
        let is_valid = computed_root == merkle_root.root;

        if is_valid {
            emit!(ProofVerified {
                wallet: computed_root,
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
    pub fn get_root(ctx: Context<GetRoot>) -> Result<[u8; 32]> {
        let merkle_root = &ctx.accounts.merkle_root;
        Ok(merkle_root.root)
    }

    /// Query if a wallet is registered (DEPRECATED)
    ///
    /// # ⚠️ DEPRECATED
    /// This function is BROKEN and will be removed in a future version.
    ///
    /// The implementation compares wallet address directly with merkle root,
    /// which is mathematically incorrect. Identity verification should be done
    /// using `verify_proof()` with proper Merkle proofs instead.
    ///
    /// # Migration Guide
    ///
    /// ## Before (Deprecated)
    /// *Usar el método `is_registered()` ha sido deprecado porque compara la dirección del wallet directamente con la raíz del árbol de Merkle, lo cual es matemáticamente incorrecto.*
    ///
    /// ```text
    /// // DEPRECATED - No usar en producción
    /// let is_registered = program.methods.is_registered(wallet).rpc();
    /// ```
    ///
    /// ## After (Recommended)
    /// *Generar una prueba de Merkle fuera de la cadena y verificarla:*
    ///
    /// ```text
    /// // 1. Generar Merkle proof off-chain (client-side)
    /// const proof = generateMerkleProof(wallet, merkleTree);
    ///
    /// // 2. Verificar proof on-chain
    /// await program.methods.verifyProof(
    ///   proof.proof,
    ///   proof.leaf,
    ///   proof.index
    /// ).rpc();
    /// ```
    ///
    /// # Timeline
    /// - **Deprecated:** 2026-12-29 (v0.1.0)
    /// - **Removal:** TBD (next major version after migration period)
    ///
    /// # Security Note
    /// Using `is_registered()` may lead to incorrect identity verification.
    /// Always use `verify_proof()` for production systems.
    ///
    /// # Migration Guide
    ///
    /// **Why migrate?**
    /// - `is_registered()` is mathematically broken and insecure
    /// - Always returns `false` regardless of input
    /// - Does not verify Merkle proofs
    /// - Cannot be used for production identity verification
    ///
    /// **How to migrate to `verify_proof()`:**
    ///
    /// ```rust_no_run
    /// // ❌ OLD (deprecated - DO NOT USE)
    /// let is_active = identity_verifier::is_registered(ctx, wallet)?;
    ///
    /// // ✅ NEW (production-ready)
    /// let proof_result = identity_verifier::verify_proof(
    ///     ctx,
    ///     merkle_root,
    ///     leaf,
    ///     proof,
    ///     index,
    /// )?;
    /// ```
    ///
    /// **Key Differences:**
    /// - `verify_proof()` properly validates Merkle proofs
    /// - Returns `Result<bool>` based on actual proof verification
    /// - Supports configurable Merkle roots per anchor
    /// - Secure for production use
    ///
    /// # Errors
    /// This function always returns `false` and should never be used in production.
    /// See the migration guide above for the secure alternative.
    #[deprecated(
        since = "0.1.0",
        note = "Use verify_proof() instead - is_registered() is mathematically broken and insecure"
    )]
    pub fn is_registered(_ctx: Context<IsRegistered>, _wallet: [u8; 32]) -> Result<bool> {
        // BROKEN: Always returns false - this function should NOT be used
        // See deprecation notice above for migration guidance
        msg!("⚠️ WARNING: is_registered() is deprecated. Use verify_proof() instead.");
        Ok(false)
    }
}
