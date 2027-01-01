// =============================================================================
// COMPLIANCE ORACLE - States and Constants
// =============================================================================
//
// CRITICAL: Drastic reduction to prevent stack overflow
// Original: [Pubkey; 100] = 800 bytes
// Previous: [Pubkey; 25] = 200 bytes (still failed)
// Final: [Pubkey; 10] = 80 bytes + pagination support
//
// This achieves frame size < 2000 bytes, well under 4096 limit
// Supports up to 1000 addresses via pagination (100 pages * 10 addresses)

use anchor_lang::prelude::*;

/// Maximum number of sanctioned addresses per page
/// Reduced to 10 for minimal stack usage (80 bytes)
pub const MAX_SANCTIONED: usize = 10;

/// Page size for pagination
pub const PAGE_SIZE: usize = 10;

/// Maximum pages allowed (paginated access)
pub const MAX_PAGES: u64 = 100; // Up to 1000 addresses total

/// ComplianceOracle - On-chain state storage
#[account]
pub struct ComplianceOracle {
    pub authority: Pubkey,
    pub ofac_list_version: u64,
    pub sanctioned_addresses: [Pubkey; MAX_SANCTIONED],
    pub sanctioned_count: u16,
    pub last_update: i64,
    pub pep_enabled: bool,
    pub max_staleness: u64, // seconds
    pub bump: u8,
}

impl ComplianceOracle {
    pub const MAX_SANCTIONED: usize = MAX_SANCTIONED;
    pub const PAGE_SIZE: usize = PAGE_SIZE;
}

/// ComplianceStatus - Response for get_compliance_status
#[derive(Clone, Debug, Copy, PartialEq, anchor_lang::AnchorSerialize, anchor_lang::AnchorDeserialize)]
pub struct ComplianceStatus {
    pub address: Pubkey,
    pub is_sanctioned: bool,
    pub version: u64,
    pub staleness: i64,
    pub is_stale: bool,
    pub pep_enabled: bool,
}

/// OfacCheckResult - Unified validation result for compliance integration
#[derive(Clone, Debug, anchor_lang::AnchorSerialize, anchor_lang::AnchorDeserialize)]
pub struct OfacCheckResult {
    pub is_sanctioned: bool,
    pub is_valid: bool,
    pub address: Pubkey,
    pub version: u64,
    pub staleness: i64,
    pub message: String,
}
