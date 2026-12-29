//! Proof of Reserves Program for Aegis RWA
//!
//! This program implements proof of reserves for RWA tokens.
//! It allows auditors to submit attestations and provides
//! verifiable proofs of reserve backing.
//!
//! # Features
//! - Attestation submission with quorum validation
//! - Merkle proof verification for reserves
//! - Real-time health ratio calculation
//! - Deficit detection and alerts

#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]

pub mod contexts;
pub mod errors;
pub mod events;
pub mod states;

pub use errors::ErrorCode;
pub use states::*;

use anchor_lang::prelude::*;

declare_id!("F7x8L9mPqJ8nV3wH4fG0bR2cT7yL5uN9sD3aF6hM0xWz");

// =============================================================================
// CONSTANTS
// =============================================================================

/// Minimum number of attestations required for quorum
pub const MIN_QUORUM: u16 = 3;

/// Maximum attestation staleness (30 days in seconds)
pub const MAX_ATTESTATION_STALENESS: i64 = 30 * 24 * 3600;

/// Minimum health ratio threshold (100% = fully backed)
pub const MIN_HEALTH_RATIO: u128 = 10000; // 100.00% with 2 decimals

/// Deficit warning threshold (90% health)
pub const DEFICIT_WARNING_THRESHOLD: u128 = 9000;

/// Critical deficit threshold (75% health)
pub const CRITICAL_DEFICIT_THRESHOLD: u128 = 7500;

// =============================================================================
// PROGRAM STRUCTURE
// =============================================================================

#[program]
pub mod proof_of_reserves {
    use super::*;

    /// Submit reserve attestation from an auditor
    ///
    /// Requires quorum validation before attestation is considered valid.
    /// Attenuation includes all assets and liabilities for the token.
    ///
    /// # Arguments
    /// * `ctx` - SubmitAttestation context
    /// * `attestation_id` - Unique attestation identifier
    /// * `total_assets` - Total reserve value (with decimals)
    /// * `total_liabilities` - Total token supply (with decimals)
    pub fn submit_attestation(
        ctx: Context<SubmitAttestation>,
        attestation_id: String,
        total_assets: u64,
        total_liabilities: u64,
    ) -> Result<()> {
        let attestation = &mut ctx.accounts.attestation;
        
        // Calculate health ratio
        let health_ratio = if total_liabilities > 0 {
            (total_assets as u128 * 10000) / (total_liabilities as u128)
        } else {
            10000 // 100% if no liabilities
        };
        
        // Store attestation data
        attestation.attestation_id = attestation_id;
        attestation.total_assets = total_assets;
        attestation.total_liabilities = total_liabilities;
        attestation.health_ratio = health_ratio as u64;
        attestation.timestamp = Clock::get()?.unix_timestamp;
        attestation.attester = ctx.accounts.attester.key();
        attestation.is_valid = false; // Will be validated by quorum
        
        emit!(AttestationSubmitted {
            attestation_id: attestation.attestation_id.clone(),
            total_assets,
            total_liabilities,
            health_ratio: health_ratio as u64,
            attester: attestation.attester,
            timestamp: attestation.timestamp,
        });
        
        msg!("✅ Attestation submitted: {} (health: {}%)", 
             attestation.attestation_id, health_ratio / 100);
        
        Ok(())
    }

    /// Verify merkle proof for reserves
    ///
    /// Allows anyone to verify that specific reserves are included
    /// in the attestation without revealing the full attestation.
    ///
    /// # Arguments
    /// * `ctx` - VerifyProof context
    /// * `leaf` - Reserve leaf hash
    /// * `proof` - Merkle proof
    /// * `index` - Leaf index
    pub fn verify_proof(
        ctx: Context<VerifyProof>,
        leaf: [u8; 32],
        proof: Vec<[u8; 32]>,
        index: u64,
    ) -> Result<bool> {
        let merkle_root = &ctx.accounts.merkle_root;
        
        // Compute the reconstructed root
        let computed_root = utils::compute_merkle_root(&leaf, &proof, index)?;
        
        // Compare with stored root
        let is_valid = computed_root == merkle_root.root;
        
        emit!(ProofVerified {
            leaf,
            is_valid,
            merkle_root: merkle_root.root,
            timestamp: Clock::get()?.unix_timestamp,
        });
        
        msg!("✅ Proof verification: {}", if is_valid { "valid" } else { "invalid" });
        
        Ok(is_valid)
    }

    /// Get current reserves health status
    ///
    /// Returns current health metrics based on latest attestation.
    ///
    /// # Returns
    /// HealthStatus with all current metrics
    pub fn get_reserves_health(
        ctx: Context<GetReservesHealth>,
    ) -> Result<HealthStatus> {
        let attestation = &ctx.accounts.attestation;
        
        // Determine health status
        let health_status = if attestation.health_ratio as u128 >= MIN_HEALTH_RATIO {
            HealthStatusType::Healthy
        } else if attestation.health_ratio as u128 >= DEFICIT_WARNING_THRESHOLD {
            HealthStatusType::Warning
        } else if attestation.health_ratio as u128 >= CRITICAL_DEFICIT_THRESHOLD {
            HealthStatusType::Critical
        } else {
            HealthStatusType::Deficit
        };
        
        // Check attestation staleness
        let is_stale = Clock::get()?.unix_timestamp - attestation.timestamp > MAX_ATTESTATION_STALENESS;
        
        let health_status_info = HealthStatus {
            health_ratio: attestation.health_ratio,
            is_healthy: health_status == HealthStatusType::Healthy,
            status: health_status,
            is_stale,
            total_assets: attestation.total_assets,
            total_liabilities: attestation.total_liabilities,
            timestamp: attestation.timestamp,
            attester: attestation.attester,
        };
        
        emit!(HealthStatusChecked {
            health_ratio: attestation.health_ratio,
            status: health_status as u8,
            is_stale,
            timestamp: Clock::get()?.unix_timestamp,
        });
        
        Ok(health_status_info)
    }

    /// Submit attestation using attestation account PDA
    ///
    /// This version uses PDA instead of string ID for better Anchor compatibility
    pub fn submit_attestation_pda(
        ctx: Context<SubmitAttestationPda>,
        total_assets: u64,
        total_liabilities: u64,
    ) -> Result<()> {
        let attestation = &mut ctx.accounts.attestation;
        
        // Calculate health ratio
        let health_ratio = if total_liabilities > 0 {
            (total_assets as u128 * 10000) / (total_liabilities as u128)
        } else {
            10000 // 100% if no liabilities
        };
        
        // Store attestation data
        attestation.total_assets = total_assets;
        attestation.total_liabilities = total_liabilities;
        attestation.health_ratio = health_ratio as u64;
        attestation.timestamp = Clock::get()?.unix_timestamp;
        attestation.attester = ctx.accounts.attester.key();
        attestation.is_valid = false; // Will be validated by quorum
        attestation.approval_count = 0;
        attestation.approved_at = None;
        
        emit!(AttestationSubmitted {
            attestation_id: "pda".to_string(), // Simplified ID
            total_assets,
            total_liabilities,
            health_ratio: health_ratio as u64,
            attester: attestation.attester,
            timestamp: attestation.timestamp,
        });
        
        msg!("✅ Attestation submitted (health: {}%)", health_ratio / 100);
        
        Ok(())
    }

    /// Approve attestation when quorum is reached
    ///
    /// Multiple attestations can reference the same attestation.
    /// When quorum is reached, the attestation is considered valid.
    pub fn approve_attestation(
        ctx: Context<ApproveAttestation>,
    ) -> Result<()> {
        let mut attestation = ctx.accounts.attestation.load_mut()?;
        
        // Check if attestation is already approved
        require!(!attestation.is_valid, ErrorCode::AttestationIsApproved);
        
        // Increment approval count
        attestation.approval_count = attestation.approval_count + 1;
        let approval_count = attestation.approval_count;
        
        msg!("✅ Attestation approval count: {}", approval_count);
        
        // Check if quorum is reached
        if approval_count >= MIN_QUORUM {
            attestation.is_valid = true;
            attestation.approved_at = Some(Clock::get()?.unix_timestamp);
            
            emit!(QuorumReached {
                attestation_id: "pda-attestation".to_string(),
                approval_count: MIN_QUORUM,
                timestamp: attestation.approved_at.unwrap(),
            });
            
            msg!("✅ Quorum reached: {} approvals", MIN_QUORUM);
        }
        
        Ok(())
    }

    /// Initialize the proof of reserves state
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.authority = ctx.accounts.authority.key();
        state.min_quorum = MIN_QUORUM;
        state.last_health_check = 0;
        state.bump = ctx.bumps.state;
        
        emit!(ProofOfReservesInitialized {
            authority: state.authority,
            timestamp: Clock::get()?.unix_timestamp,
        });
        
        msg!("✅ Proof of reserves initialized by {}", state.authority);
        
        Ok(())
    }
}

// =============================================================================
// UTILS
// =============================================================================

mod utils {
    use super::*;
    use sha2::{Digest, Sha256};

    /// Compute Merkle root from leaf and proof
    pub fn compute_merkle_root(
        leaf: &[u8; 32],
        proof: &[[u8; 32]],
        mut index: u64,
    ) -> Result<[u8; 32]> {
        let mut current = *leaf;
        
        for sibling in proof {
            current = if index % 2 == 0 {
                // Current is left child
                hash_pair(&current, sibling)
            } else {
                // Current is right child
                hash_pair(sibling, &current)
            };
            index /= 2;
        }
        
        Ok(current)
    }

    /// Hash pair for Merkle tree
    fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(left);
        hasher.update(right);
        hasher.finalize().into()
    }
}
