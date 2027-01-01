//! Proof of Reserves - States

use anchor_lang::prelude::*;

/// Main attestation account
#[account]
pub struct ReserveAttestation {
    /// Unique attestation identifier
    pub attestation_id: String,
    /// Total reserve assets (with decimals)
    pub total_assets: u64,
    /// Total token liabilities (with decimals)
    pub total_liabilities: u64,
    /// Health ratio (10000 = 100.00%)
    pub health_ratio: u64,
    /// Attestation timestamp
    pub timestamp: i64,
    /// Attester authority
    pub attester: Pubkey,
    /// Approval count (quorum tracking)
    pub approval_count: u16,
    /// Is attestation valid (quorum reached)
    pub is_valid: bool,
    /// Approval timestamp (when quorum reached)
    pub approved_at: Option<i64>,
    /// Bump seed
    pub bump: u8,
}

impl ReserveAttestation {
    pub const SIZE: usize = 32 + 8 + 8 + 8 + 8 + 32 + 2 + 1 + 8 + 1;
}

/// State account for proof of reserves
#[account]
pub struct ProofOfReservesState {
    /// Authority (can update quorum settings)
    pub authority: Pubkey,
    /// Minimum quorum required
    pub min_quorum: u16,
    /// Last health check timestamp
    pub last_health_check: i64,
    /// Bump seed
    pub bump: u8,
}

impl ProofOfReservesState {
    pub const SIZE: usize = 32 + 2 + 8 + 1;
}

/// Config account for additional settings
#[account]
pub struct Config {
    /// Maximum attestations per day
    pub max_attestations_per_day: u64,
    /// Minimum time between attestations (seconds)
    pub min_attestation_interval: i64,
    /// Bump seed
    pub bump: u8,
}

impl Config {
    pub const SIZE: usize = 8 + 8 + 1;
}
