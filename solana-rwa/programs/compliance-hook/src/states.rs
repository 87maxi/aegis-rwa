// =============================================================================
// COMPLIANCE HOOK - States
// =============================================================================
//
// This module defines the on-chain data structures for the compliance hook program.
//
// ConfigAccount (PDA): [b"config"]
//   - Stores compliance rules and configuration
//
// Rust Basics:
// ------------
//
// 1. #[account] (like Python @dataclass with validation):
//    - Defines on-chain account structure
//    - Automatically serialized/deserialized with Borsh
//    - Used with Account<'info, T> or AccountLoader<'info, T>
//
// 2. Impl blocks (like Python class methods):
//    - impl StructName { ... }
//    - Can have associated functions (static methods)
//    - Used for constants and helper methods
//
// 3. String storage in PDAs:
//    - Strings must be fixed-size or use Vector
//    - For on-chain: use fixed-size arrays with null termination
//    - Or use String (Anchor handles serialization)
//    - Set MAX_* limits for string lengths

use anchor_lang::prelude::*;

// =============================================================================
// CONSTANTS
// =============================================================================

/// Maximum length for pause reason string
pub const MAX_PAUSE_REASON_LENGTH: usize = 64;

/// Default max transfer amount (1M tokens with 6 decimals = 1,000,000)
pub const DEFAULT_MAX_TRANSFER_AMOUNT: Option<u64> = Some(1_000_000_000_000u64);

/// Default max stale seconds for price feeds (60 seconds)
pub const DEFAULT_PRICE_STALENESS_LIMIT: i64 = 60;

/// Default max confidence interval for price feeds (5%)
pub const DEFAULT_PRICE_CONFIDENCE_LIMIT: u64 = 5;

/// Default max stale seconds for attestation (24 hours)
pub const DEFAULT_ATTESTATION_STALENESS_LIMIT: i64 = 24 * 3600;

/// Minimum quorum for attestation (3 of 5)
pub const DEFAULT_MIN_QUORUM: u16 = 3;

// =============================================================================
// ENUMS
// =============================================================================

/// Compliance check result
#[derive(Clone, Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum ComplianceCheckResult {
    /// Transfer allowed
    Allowed,
    /// Transfer blocked - KYC required
    BlockedNoKyc,
    /// Transfer blocked - AML check failed
    BlockedAmlCheck,
    /// Transfer blocked - Sanctioned address
    BlockedSanctioned,
    /// Transfer blocked - Price stale
    BlockedStalePrice,
    /// Transfer blocked - Low price confidence
    BlockedLowConfidence,
    /// Transfer blocked - Insufficient reserves
    BlockedInsufficientReserves,
    /// Transfer blocked - Attestation expired
    BlockedAttestationExpired,
    /// Transfer paused by admin
    BlockedPaused,
}

/// Price feed status
#[derive(Clone, Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum PriceFeedStatus {
    /// Price feed is healthy
    Healthy,
    /// Price feed is stale
    Stale,
    /// Price feed has low confidence
    LowConfidence,
    /// Price feed not found
    NotFound,
}

/// Attestation status
#[derive(Clone, Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum AttestationStatus {
    /// Attestation is valid
    Valid,
    /// Attestation has no quorum
    NoQuorum,
    /// Attestation is stale
    Stale,
    /// Attestation not found
    NotFound,
}

// =============================================================================
// STRUCTS
// =============================================================================

/// ConfigAccount - Stores all compliance rules and configuration
///
/// PDA Seeds: [b"config"]
/// Size: ~150 bytes (with String)
///
/// Fields:
/// - authority: Admin authority who can update config
/// - paused: Emergency pause flag
/// - kyc_required: Require KYC verification
/// - ofac_check: Require OFAC/sanctions check
/// - max_transfer_amount: Max amount per transfer (None = unlimited)
/// - last_update: Last configuration update timestamp
/// - bump: PDA bump seed
/// - pause_reason: Reason for pause (if paused)
/// - price_feed_id: Pyth price feed ID for validation
/// - price_staleness_limit: Max seconds since last price update
/// - price_confidence_limit: Max confidence interval percentage
/// - attestation_pda: Reserve attestation PDA
/// - attestation_staleness_limit: Max seconds since attestation
/// - min_quorum: Minimum signatures for attestation
#[account]
#[derive(Debug)]
pub struct ConfigAccount {
    /// Authority who can update configuration
    pub authority: Pubkey,

    /// Emergency pause flag - blocks all transfers if true
    pub paused: bool,

    /// Require KYC verification before transfer
    pub kyc_required: bool,

    /// Require OFAC/sanctions check before transfer
    pub ofac_check: bool,

    /// Maximum transfer amount (None = unlimited)
    /// Stored as: u64 wrapped in Option
    pub max_transfer_amount: Option<u64>,

    /// Last configuration update timestamp (Unix timestamp)
    pub last_update: i64,

    /// PDA bump seed
    pub bump: u8,

    /// Reason for emergency pause (if paused)
    pub pause_reason: String,

    /// Pyth price feed ID for validation
    pub price_feed_id: Option<Pubkey>,

    /// Maximum staleness for price feed (seconds)
    pub price_staleness_limit: i64,

    /// Maximum confidence interval for price (percent)
    pub price_confidence_limit: u64,

    /// Reserve attestation PDA
    pub attestation_pda: Option<Pubkey>,

    /// Maximum staleness for attestation (seconds)
    pub attestation_staleness_limit: i64,

    /// Minimum quorum for attestation
    pub min_quorum: u16,
}

impl ConfigAccount {
    /// Create new config with defaults
    pub fn new(authority: Pubkey, bump: u8) -> Self {
        Self {
            authority,
            paused: false,
            kyc_required: true,
            ofac_check: true,
            max_transfer_amount: DEFAULT_MAX_TRANSFER_AMOUNT,
            last_update: Clock::get().unwrap().unix_timestamp,
            bump,
            pause_reason: String::new(),
            price_feed_id: None,
            price_staleness_limit: DEFAULT_PRICE_STALENESS_LIMIT,
            price_confidence_limit: DEFAULT_PRICE_CONFIDENCE_LIMIT,
            attestation_pda: None,
            attestation_staleness_limit: DEFAULT_ATTESTATION_STALENESS_LIMIT,
            min_quorum: DEFAULT_MIN_QUORUM,
        }
    }

    /// Check if transfer is allowed based on pause status
    pub fn is_transfer_allowed(&self) -> bool {
        !self.paused
    }

    /// Check if transfer exceeds limit
    pub fn transfer_exceeds_limit(&self, amount: u64) -> bool {
        match self.max_transfer_amount {
            Some(max) => amount > max,
            None => false,
        }
    }

    /// Validate price feed configuration
    pub fn validate_price_config(&self) -> bool {
        self.price_feed_id.is_some()
            && self.price_staleness_limit > 0
            && self.price_confidence_limit <= 100
    }

    /// Validate attestation configuration
    pub fn validate_attestation_config(&self) -> bool {
        self.attestation_pda.is_some()
            && self.attestation_staleness_limit > 0
            && self.min_quorum <= 5
            && self.min_quorum >= 1
    }

    /// Get compliance check reason for failure
    pub fn get_block_reason(&self, result: ComplianceCheckResult) -> String {
        match result {
            ComplianceCheckResult::BlockedPaused => {
                format!("Transfer blocked: {}", self.pause_reason)
            }
            ComplianceCheckResult::BlockedNoKyc => "Transfer blocked: KYC required".to_string(),
            ComplianceCheckResult::BlockedAmlCheck => "Transfer blocked: AML check failed".to_string(),
            ComplianceCheckResult::BlockedSanctioned => "Transfer blocked: Sanctioned address".to_string(),
            ComplianceCheckResult::BlockedStalePrice => "Transfer blocked: Price feed stale".to_string(),
            ComplianceCheckResult::BlockedLowConfidence => "Transfer blocked: Low price confidence".to_string(),
            ComplianceCheckResult::BlockedInsufficientReserves => "Transfer blocked: Insufficient reserves".to_string(),
            ComplianceCheckResult::BlockedAttestationExpired => "Transfer blocked: Attestation expired".to_string(),
            ComplianceCheckResult::Allowed => "Transfer allowed".to_string(),
        }
    }
}

/// Price validation result
#[derive(Clone, Debug, PartialEq, BorshSerialize, BorshDeserialize)]
pub struct PriceValidationResult {
    /// Valid or invalid
    pub is_valid: bool,
    /// Status of price feed
    pub status: PriceFeedStatus,
    /// Current price (optional)
    pub price: Option<i64>,
    /// Confidence interval
    pub confidence: u64,
    /// Last update timestamp
    pub last_update: i64,
    /// Staleness in seconds
    pub staleness: i64,
    /// Validation error message
    pub error_message: Option<String>,
}

/// Attestation validation result
#[derive(Clone, Debug, PartialEq, BorshSerialize, BorshDeserialize)]
pub struct AttestationValidationResult {
    /// Valid or invalid
    pub is_valid: bool,
    /// Status of attestation
    pub status: AttestationStatus,
    /// Total reserves
    pub total_reserves: u64,
    /// Total supply
    pub total_supply: u64,
    /// Reserve backing percentage
    pub backing_percentage: u64,
    /// Quorum reached
    pub quorum_reached: bool,
    /// Signature count
    pub signature_count: u16,
    /// Last attestation timestamp
    pub last_attestation: i64,
    /// Staleness in seconds
    pub staleness: i64,
    /// Validation error message
    pub error_message: Option<String>,
}

// =============================================================================
// MODULE EXPORTS
// =============================================================================

pub use states::*;
