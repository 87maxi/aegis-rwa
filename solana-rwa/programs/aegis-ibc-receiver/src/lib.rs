//! Aegis IBC Receiver Program for Solana
//!
//! This program receives IBC packets from Cosmos and syncs cross-chain data.
//! It handles:
//! 1. Merkle root updates from identity-registry
//! 2. Compliance query responses
//! 3. Reserve attestations
//!
//! # Security
//! - Relayer signature verification
//! - Replay protection via nonce
//! - Timestamp staleness checks
//! - PDA-seeded accounts

#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]

pub mod contexts;
pub mod errors;
pub mod states;
pub mod utils;
pub mod events;

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use crate::errors::ErrorCode;

declare_id!("E4x5K8mPqJ7nV2wH3fG9bR1cT6yL4uN8sD2aF5hM9xWz");

// =============================================================================
// CONSTANTS
// =============================================================================

/// Maximum packet staleness (1 hour)
pub const MAX_PACKET_STALENESS: i64 = 3600;

/// Minimum update interval for merkle roots (1 hour)
pub const MIN_UPDATE_INTERVAL: i64 = 3600;

/// Maximum relayer attempts before rotation
pub const MAX_RELAYER_ATTEMPTS: u64 = 100;

// =============================================================================
// PROGRAM STRUCTURE
// =============================================================================

#[program]
pub mod aegis_ibc_receiver {
    use super::*;

    /// Receive Merkle root update from Cosmos
    ///
    /// Verifies relayer signature, nonce, and timestamp before updating
    /// the merkle root in identity-verifier.
    pub fn receive_merkle_root_update(
        ctx: Context<ReceiveMerkleRootUpdate>,
        new_root: [u8; 32],
        timestamp: i64,
        nonce: u64,
        relayer_sig: [u8; 64],
        source_chain: String,
    ) -> Result<()> {
        // 1. Verify relayer signature
        utils::verify_relayer_signature(
            &relayer_sig,
            &new_root,
            timestamp,
            nonce,
            &ctx.accounts.relayer_authority,
        )?;

        // 2. Verify nonce (replay protection)
        require!(
            nonce > ctx.accounts.state.last_packet_nonce,
            ErrorCode::ReplayAttack
        );

        // 3. Verify timestamp (not stale)
        let clock = Clock::get()?;
        require!(
            timestamp > clock.unix_timestamp.saturating_sub(MAX_PACKET_STALENESS),
            ErrorCode::StalePacket
        );

        // 4. Update state
        ctx.accounts.state.last_packet_nonce = nonce;
        ctx.accounts.state.last_merkle_root = new_root;
        ctx.accounts.state.last_merkle_update = timestamp;

        // 5. Emit event
        emit!(MerkleRootReceived {
            new_root,
            nonce,
            relayer: ctx.accounts.relayer_authority.key(),
            timestamp,
            source_chain,
        });

        msg!("✅ Merkle root received from {}: {}", source_chain, hex::encode(new_root));

        Ok(())
    }

    /// Receive compliance query response
    pub fn receive_compliance_response(
        ctx: Context<ReceiveComplianceResponse>,
        query_id: String,
        is_valid: bool,
        reason: String,
        timestamp: i64,
        relayer_sig: [u8; 64],
    ) -> Result<()> {
        // Verify relayer signature
        utils::verify_relayer_signature(
            &relayer_sig,
            query_id.as_bytes(),
            timestamp,
            ctx.accounts.state.last_packet_nonce,
            &ctx.accounts.relayer_authority,
        )?;

        // Verify timestamp
        let clock = Clock::get()?;
        require!(
            timestamp > clock.unix_timestamp.saturating_sub(MAX_PACKET_STALENESS),
            ErrorCode::StalePacket
        );

        // Store compliance result
        let mut pending_queries = ctx.accounts.state.pending_queries;
        if let Some(entry) = pending_queries.get_mut(&query_id) {
            entry.is_valid = is_valid;
            entry.reason = reason;
            entry.timestamp = timestamp;
            entry.resolved = true;
        }

        ctx.accounts.state.pending_queries = pending_queries;

        emit!(ComplianceResponseReceived {
            query_id,
            is_valid,
            relayer: ctx.accounts.relayer_authority.key(),
            timestamp,
        });

        msg!("✅ Compliance response for {}: valid={}", query_id, is_valid);

        Ok(())
    }

    /// Receive reserve attestation
    pub fn receive_reserve_attestation(
        ctx: Context<ReceiveReserveAttestation>,
        attestation_id: String,
        assets_bytes: Vec<u8>,
        liabilities_bytes: Vec<u8>,
        proof_bytes: Vec<u8>,
        timestamp: i64,
        relayer_sig: [u8; 64],
    ) -> Result<()> {
        // Verify relayer signature
        utils::verify_relayer_signature(
            &relayer_sig,
            attestation_id.as_bytes(),
            timestamp,
            ctx.accounts.state.last_packet_nonce,
            &ctx.accounts.relayer_authority,
        )?;

        // Verify timestamp
        let clock = Clock::get()?;
        require!(
            timestamp > clock.unix_timestamp.saturating_sub(MAX_PACKET_STALENESS),
            ErrorCode::StalePacket
        );

        // Verify attestation (signature aggregation)
        // TODO: Implement multi-sig verification for attestations
        utils::verify_attestation_validity(&attestation_id)?;

        // Store attestation
        ctx.accounts.state.last_attestation_id = attestation_id;
        ctx.accounts.state.last_attestation_time = timestamp;

        emit!(ReserveAttestationReceived {
            attestation_id,
            timestamp,
            relayer: ctx.accounts.relayer_authority.key(),
        });

        msg!("✅ Reserve attestation received: {}", attestation_id);

        Ok(())
    }

    /// Update relayer authority
    pub fn update_relayer_authority(
        ctx: Context<UpdateRelayerAuthority>,
        new_authority: Pubkey,
    ) -> Result<()> {
        let current_authority = &ctx.accounts.authority;
        require!(current_authority.is_signer, ErrorCode::Unauthorized);
        require!(current_authority.key() == ctx.accounts.config.authority, ErrorCode::Unauthorized);

        ctx.accounts.config.authority = new_authority;

        emit!(RelayerAuthorityUpdated {
            new_authority,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Relayer authority updated to {}", new_authority);

        Ok(())
    }
}

// =============================================================================
// CONTEXTS
// =============================================================================

use crate::contexts::*;
use crate::errors::*;
use crate::states::*;

// =============================================================================
// UTILS
// =============================================================================

use crate::utils::*;
