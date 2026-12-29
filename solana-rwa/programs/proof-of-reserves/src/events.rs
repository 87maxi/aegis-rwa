//! Proof of Reserves - Events

use anchor_lang::prelude::*;

/// Emitted when attestation is submitted
#[event]
pub struct AttestationSubmitted {
    /// Attestation ID
    pub attestation_id: String,
    /// Total assets
    pub total_assets: u64,
    /// Total liabilities
    pub total_liabilities: u64,
    /// Health ratio (10000 = 100%)
    pub health_ratio: u64,
    /// Attester
    pub attester: Pubkey,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when proof is verified
#[event]
pub struct ProofVerified {
    /// Leaf hash
    pub leaf: [u8; 32],
    /// Verification result
    pub is_valid: bool,
    /// Merkle root
    pub merkle_root: [u8; 32],
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when health status is checked
#[event]
pub struct HealthStatusChecked {
    /// Health ratio
    pub health_ratio: u64,
    /// Status type (0=Healthy, 1=Warning, 2=Critical, 3=Deficit)
    pub status: u8,
    /// Is attestation stale
    pub is_stale: bool,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when quorum is reached
#[event]
pub struct QuorumReached {
    /// Attestation ID
    pub attestation_id: String,
    /// Approval count
    pub approval_count: u16,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when proof of reserves is initialized
#[event]
pub struct ProofOfReservesInitialized {
    /// Authority
    pub authority: Pubkey,
    /// Timestamp
    pub timestamp: i64,
}
