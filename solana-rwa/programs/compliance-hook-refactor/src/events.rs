//! Compliance Hook Refactor - Events
//!
//! Simplified event definitions for off-chain tracking.

use anchor_lang::prelude::*;

/// Emitted when config is initialized
#[event]
pub struct ConfigInitialized {
    pub authority: Pubkey,
    pub timestamp: i64,
}

/// Emitted when config is updated
#[event]
pub struct ConfigUpdated {
    pub authority: Pubkey,
    pub merkle_proof_required: bool,
    pub timestamp: i64,
}

/// Emitted when emergency pause is activated
#[event]
pub struct EmergencyPauseActivated {
    pub authority: Pubkey,
    pub timestamp: i64,
    pub reason: String,
}

/// Emitted when emergency pause is removed
#[event]
pub struct EmergencyUnpaused {
    pub authority: Pubkey,
    pub timestamp: i64,
}

/// Emitted when transfer is validated
#[event]
pub struct TransferValidated {
    pub transfer_authority: Pubkey,
    pub sender: Pubkey,
    pub receiver: Pubkey,
    pub mint: Pubkey,
    pub timestamp: i64,
}

/// Emitted after compliance check (final result)
#[event]
pub struct TransferComplianceCheck {
    pub sender: Pubkey,
    pub receiver: Pubkey,
    pub timestamp: i64,
    pub kyc_valid: bool,
    pub ofac_valid: bool,
    pub price_valid: bool,
    pub attestation_valid: bool,
    pub allowed: bool,
    pub reason: String,
}
