// =============================================================================
// COMPLIANCE HOOK - Oracle Integration Types
// =============================================================================
//
// Este módulo define las estructuras de datos importadas de otros programas
// para permitir validaciones CPI en transfer_hook
//
// Oracle Accounts:
// - identity-registry: IdentityRegistryState, IdentityAccount
// - compliance-oracle: ComplianceOracle  
// - pyth-mock: PriceFeed
// - reserve-oracle: Attestation
// =============================================================================

use anchor_lang::prelude::*;

// =============================================================================
// IDENTITY-REGISTRY ACCOUNTS (imported for KYC validation)
// =============================================================================

/// IdentityRegistryState - Imported from identity-registry program
/// PDA: [b"registry"]
#[account]
#[derive(Debug)]
#[repr(C)]
pub struct IdentityRegistryState {
    pub owner: Pubkey,
    pub registry_bump: u8,
}

/// IdentityAccount - Imported from identity-registry program
/// PDA: [b"identity", registry, wallet]
#[account]
#[derive(Debug)]
#[repr(C)]
pub struct IdentityAccount {
    pub wallet: Pubkey,
    pub identity: Pubkey,
    pub name: [u8; 32],
    pub identity_data: [u8; 64],
    pub metadata_uri: [u8; 64],
    pub symbol: [u8; 10],
    pub bump: u8,
    pub _padding: [u8; 5],
} // Total: 240 bytes

// =============================================================================
// COMPLIANCE-ORACLE ACCOUNT (imported for OFAC validation)
// =============================================================================

/// ComplianceOracle - Imported from compliance-oracle program
/// PDA: [b"oracle"]
#[account]
#[derive(Debug)]
#[repr(C)]
pub struct ComplianceOracle {
    pub authority: Pubkey,
    pub ofac_list_version: u64,
    pub sanctioned_addresses: [Pubkey; 100],
    pub sanctioned_count: u16,
    pub last_update: i64,
    pub pep_enabled: bool,
    pub max_staleness: u64,
    pub bump: u8,
}

impl ComplianceOracle {
    pub const MAX_SANCTIONED: usize = 100;
}

// =============================================================================
// PYTH-MOCK ACCOUNT (imported for Price validation)
// =============================================================================

/// PriceFeed - Imported from pyth-mock program
/// PDA: [b"feed", feed_id]
#[account]
#[derive(Debug)]
#[repr(C)]
pub struct PriceFeed {
    pub feed_id: Pubkey,
    pub price: i64,
    pub confidence: u64,
    pub expo: i32,
    pub publish_time: i64,
    pub authority: Pubkey,
    pub bump: u8,
}

// =============================================================================
// RESERVE-ORACLE ACCOUNT (imported for Attestation validation)
// =============================================================================

/// Attestation - Imported from reserve-oracle program
/// PDA: [b"attestation"]
#[account]
#[derive(Debug)]
#[repr(C)]
pub struct Attestation {
    pub total_reserves: u64,
    pub total_supply: u64,
    pub custodians: [Pubkey; 5],
    pub signatures: [Pubkey; 5],
    pub signature_count: u16,
    pub quorum_reached: bool,
    pub min_quorum: u16,
    pub max_staleness: u64,
    pub timestamp: i64,
    pub authority: Pubkey,
    pub bump: u8,
}

// =============================================================================
// VALIDATION RESULTS
// =============================================================================

/// KYC Verification Result
#[derive(Clone, Debug)]
pub struct KycResult {
    pub is_valid: bool,
    pub is_registered: bool,
    pub wallet: Pubkey,
    pub error_message: Option<String>,
}

/// OFAC/Sanctions Check Result
#[derive(Clone, Debug)]
pub struct OfacResult {
    pub is_sanctioned: bool,
    pub is_valid: bool,
    pub address: Pubkey,
    pub version: u64,
    pub staleness: i64,
    pub is_stale: bool,
    pub error_message: Option<String>,
}

/// Price Validation Result
#[derive(Clone, Debug)]
pub struct PriceResult {
    pub is_valid: bool,
    pub status: String,
    pub price: i64,
    pub confidence: u64,
    pub last_update: i64,
    pub staleness: i64,
    pub is_stale: bool,
    pub is_low_confidence: bool,
    pub error_message: String,
}

/// Attestation Validation Result
#[derive(Clone, Debug)]
pub struct AttestationResult {
    pub is_valid: bool,
    pub status: String,
    pub total_reserves: u64,
    pub total_supply: u64,
    pub backing_percentage: f64,
    pub quorum_reached: bool,
    pub signature_count: u16,
    pub last_attestation: i64,
    pub staleness: i64,
    pub is_stale: bool,
    pub is_backed: bool,
    pub error_message: String,
}
