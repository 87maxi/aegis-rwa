// =============================================================================
// COMPLIANCE HOOK - Events
// =============================================================================
//
// This module defines all events emitted by the compliance hook program.
// Events are used for off-chain tracking and audit trails.
//
// Events emitted:
// - ConfigInitialized
// - ConfigUpdated
// - EmergencyPauseActivated
// - EmergencyUnpaused
// - TransferValidated
// - TransferComplianceCheck

use anchor_lang::prelude::*;

/// ConfigInitialized - Emitted when config is first initialized
#[event]
#[derive(Debug)]
pub struct ConfigInitialized {
    /// Authority who initialized
    pub authority: Pubkey,
    /// Timestamp of initialization
    pub timestamp: i64,
}

/// ConfigUpdated - Emitted when config is updated
#[event]
#[derive(Debug)]
pub struct ConfigUpdated {
    /// Authority who updated
    pub authority: Pubkey,
    /// KYC required flag
    pub kyc_required: bool,
    /// OFAC check flag
    pub ofac_check: bool,
    /// Timestamp of update
    pub timestamp: i64,
}

/// EmergencyPauseActivated - Emitted when emergency pause is activated
#[event]
#[derive(Debug)]
pub struct EmergencyPauseActivated {
    /// Authority who paused
    pub authority: Pubkey,
    /// Timestamp of pause
    pub timestamp: i64,
    /// Reason for pause
    pub reason: String,
}

/// EmergencyUnpaused - Emitted when transfers are resumed
#[event]
#[derive(Debug)]
pub struct EmergencyUnpaused {
    /// Authority who unpause
    pub authority: Pubkey,
    /// Timestamp of un-pause
    pub timestamp: i64,
}

/// TransferValidated - Emitted when transfer passes validation
#[event]
#[derive(Debug)]
pub struct TransferValidated {
    /// Sender address
    pub sender: Pubkey,
    /// Receiver address
    pub receiver: Pubkey,
    /// Timestamp of validation
    pub timestamp: i64,
}

/// TransferComplianceCheck - Emitted with detailed compliance check results
#[event]
#[derive(Debug)]
pub struct TransferComplianceCheck {
    /// Sender address
    pub sender: Pubkey,
    /// Receiver address
    pub receiver: Pubkey,
    /// Timestamp of check
    pub timestamp: i64,
    /// KYC validation result
    pub kyc_valid: bool,
    /// OFAC validation result
    pub ofac_valid: bool,
    /// Price validation result
    pub price_valid: bool,
    /// Attestation validation result
    pub attestation_valid: bool,
    /// Whether transfer is allowed
    pub allowed: bool,
    /// Reason for decision
    pub reason: String,
}
