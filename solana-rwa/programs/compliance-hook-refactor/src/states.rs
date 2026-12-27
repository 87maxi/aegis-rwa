//! Compliance Hook Refactor - States
//!
//! Simplified ConfigAccount - removed heavy oracles

use anchor_lang::prelude::*;

/// ConfigAccount - Stores compliance rules and configuration
///
/// Simplified version: Removed heavy oracles (price, attestation)
/// to reduce compute units and security complexity.
///
/// PDA Seeds: [b"config"]
/// Size: ~150 bytes

#[account]
#[derive(Debug)]
pub struct ConfigAccount {
    /// Authority who can update configuration
    pub authority: Pubkey,

    /// Emergency pause flag - blocks all transfers if true
    pub paused: bool,

    /// Reason for emergency pause (if paused)
    pub pause_reason: String,

    /// Require Merkle proof verification
    pub merkle_proof_required: bool,

    /// ID of identity-verifier program
    pub merkle_root_program: Pubkey,

    /// Last configuration update timestamp
    pub last_update: i64,

    /// PDA bump seed
    pub bump: u8,
}

impl ConfigAccount {
    /// Create new config with defaults
    pub fn new(authority: Pubkey, bump: u8) -> Self {
        Self {
            authority,
            paused: false,
            pause_reason: String::new(),
            merkle_proof_required: true,
            merkle_root_program: Pubkey::default(),
            last_update: 0,
            bump,
        }
    }

    /// Check if transfer is allowed based on pause status
    pub fn is_transfer_allowed(&self) -> bool {
        !self.paused
    }
}
