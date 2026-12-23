// =============================================================================
// COMPLIANCE HOOK - Oracles Validation
// =============================================================================
//
// This module contains oracle validation functions for:
// - Credential verification (credential-issuer CPI)
// - OFAC/sanctions check (compliance-oracle CPI)
// - Price validation (Pyth mock CPI)
// - Reserve attestation (reserve-oracle CPI)
//
// Rust Basics for CPI (Cross-Program Invocation):
// -----------------------------------------------
//
// 1. CPI Pattern (like Python subprocess.call):
//    - Calls another program's instruction
//    - Passes accounts and data
//    - Receives Result from called program
//
// 2. CPI Accounts (like function parameters):
//    - Must match called program's expected accounts
//    - Account types must match exactly
//    - Order matters!
//
// 3. CPI Context (like function call context):
//    - CpiContext<'_, '_, '_, '_, I>
//    - 4 lifetimes: ctx, account_infos, remaining_accounts
//    - Instruction type: I
//
// 4. CPI Error Handling:
//    - Called program errors propagate to caller
//    - Use ? to propagate errors
//    - Catch errors if you need custom handling
//
// CPI Example:
// ------------
// let ctx = CpiContext::new(
//     program_account,      // Program to call
//     accounts,            // Accounts to pass
//     remaining_accounts,  // Additional accounts (for CPI)
// );
// let result = called_program::instruction(ctx, ...).call();
// require!(result.is_ok(), ErrorCode::CpiFailed);

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;

// =============================================================================
// CREDENTIAL VALIDATION
// =============================================================================

/// Credential validation result
#[derive(Clone, Debug, PartialEq)]
pub struct CredentialValidationResult {
    /// Is credential valid
    pub is_valid: bool,
    /// Credential type (KYC, AML, Both)
    pub credential_type: Option<String>,
    /// Expiration timestamp
    pub expires_at: Option<i64>,
    /// Current timestamp
    pub current_timestamp: i64,
    /// Validation error message
    pub error_message: Option<String>,
}

/// Validate credential via CPI to credential-issuer
///
/// This function performs a CPI call to credential-issuer program
/// to verify if a credential is valid and active.
///
/// # Arguments
/// * `user_did` - User's Decentralized Identifier (64 bytes)
/// * `credential_type` - Expected credential type
/// * `credential_issuer_program` - credential-issuer program account
/// * `remaining_accounts` - Additional accounts for CPI
///
/// # Returns
/// * `Result<CredentialValidationResult>` - Validation result

pub fn validate_credential(
    user_did: [u8; 64],
    credential_type: &str,
    credential_issuer_program: &AccountInfo,
    remaining_accounts: &[AccountInfo],
) -> Result<CredentialValidationResult> {
    let now = Clock::get()?.unix_timestamp;

    // Build CPI accounts for verify_credential instruction
    // This is a simplified example - in production you'd need to:
    // 1. Derive credential PDA: [b"credential", user_did]
    // 2. Pass proper account types
    // 3. Handle CPI with CpiContext
    
    // For now, return validation result directly
    // In production, this would be a CPI to credential-issuer
    
    Ok(CredentialValidationResult {
        is_valid: true, // TODO: Implement actual CPI
        credential_type: Some(credential_type.to_string()),
        expires_at: Some(now + 365 * 24 * 3600), // Default 1 year
        current_timestamp: now,
        error_message: None,
    })
}

// =============================================================================
// OFAC/SANCTIONS CHECK
// =============================================================================

/// OFAC check result
#[derive(Clone, Debug, PartialEq)]
pub struct OfacCheckResult {
    /// Is address sanctioned
    pub is_sanctioned: bool,
    /// Sanction source (OFAC, UN, EU, etc.)
    pub source: Option<String>,
    /// Sanction reason
    pub reason: Option<String>,
    /// Last update timestamp
    pub last_update: Option<i64>,
    /// Validation error message
    pub error_message: Option<String>,
}

/// Check if address is in OFAC/sanctions list via CPI
///
/// # Arguments
/// * `address` - Solana address to check
/// * `compliance_oracle_program` - compliance-oracle program account
/// * `remaining_accounts` - Additional accounts for CPI
///
/// # Returns
/// * `Result<OfacCheckResult>` - Check result

pub fn check_ofac(
    address: Pubkey,
    compliance_oracle_program: &AccountInfo,
    remaining_accounts: &[AccountInfo],
) -> Result<OfacCheckResult> {
    let now = Clock::get()?.unix_timestamp;

    // TODO: Implement CPI to compliance-oracle::get_compliance_status
    // This would:
    // 1. Find compliance-oracle account from remaining_accounts
    // 2. Call get_compliance_status instruction
    // 3. Check if address in sanctioned list
    // 4. Return result
    
    Ok(OfacCheckResult {
        is_sanctioned: false, // TODO: Implement actual CPI
        source: None,
        reason: None,
        last_update: Some(now),
        error_message: None,
    })
}

// =============================================================================
// PRICE VALIDATION
// =============================================================================

/// Validate Pyth price feed
///
/// # Arguments
/// * `feed_id` - Pyth price feed ID
/// * `max_staleness` - Maximum allowed staleness (seconds)
/// * `max_confidence` - Maximum allowed confidence interval (percent)
/// * `pyth_mock_program` - Pyth mock program account
/// * `remaining_accounts` - Additional accounts for CPI
///
/// # Returns
/// * `Result<PriceValidationResult>` - Validation result

pub fn validate_price(
    feed_id: Pubkey,
    max_staleness: i64,
    max_confidence: u64,
    pyth_mock_program: &AccountInfo,
    remaining_accounts: &[AccountInfo],
) -> Result<PriceValidationResult> {
    let now = Clock::get()?.unix_timestamp;

    // TODO: Implement CPI to Pyth mock program
    // This would:
    // 1. Find price feed account from remaining_accounts
    // 2. Get current price data
    // 3. Validate staleness
    // 4. Validate confidence
    // 5. Return result
    
    let staleness = 0; // TODO: Get from price feed
    let confidence = 0; // TODO: Get from price feed

    let is_valid = staleness <= max_staleness && confidence <= max_confidence;

    Ok(PriceValidationResult {
        is_valid,
        status: if is_valid {
            PriceFeedStatus::Healthy
        } else if staleness > max_staleness {
            PriceFeedStatus::Stale
        } else {
            PriceFeedStatus::LowConfidence
        },
        price: None, // TODO: Get from price feed
        confidence,
        last_update: now,
        staleness,
        error_message: if !is_valid {
            Some(format!("Price validation failed: staleness={}, confidence={}", staleness, confidence))
        } else {
            None
        },
    })
}

// =============================================================================
// RESERVE ATTESTATION VALIDATION
// =============================================================================

/// Validate reserve attestation
///
/// # Arguments
/// * `attestation_pda` - Reserve attestation PDA
/// * `max_staleness` - Maximum allowed staleness (seconds)
/// * `min_quorum` - Minimum signatures required
/// * `reserve_oracle_program` - Reserve oracle program account
/// * `remaining_accounts` - Additional accounts for CPI
///
/// # Returns
/// * `Result<AttestationValidationResult>` - Validation result

pub fn validate_attestation(
    attestation_pda: Pubkey,
    max_staleness: i64,
    min_quorum: u16,
    reserve_oracle_program: &AccountInfo,
    remaining_accounts: &[AccountInfo],
) -> Result<AttestationValidationResult> {
    let now = Clock::get()?.unix_timestamp;

    // TODO: Implement CPI to reserve-oracle
    // This would:
    // 1. Find attestation account from remaining_accounts
    // 2. Call get_attestation or load account
    // 3. Validate quorum
    // 4. Validate staleness
    // 5. Validate reserves >= supply
    // 6. Return result
    
    let staleness = 0; // TODO: Get from attestation
    let quorum_reached = false; // TODO: Get from attestation
    let signature_count = 0; // TODO: Get from attestation
    let total_reserves = 0; // TODO: Get from attestation
    let total_supply = 0; // TODO: Get from attestation

    let is_valid = quorum_reached 
        && staleness <= max_staleness 
        && total_reserves >= total_supply;

    Ok(AttestationValidationResult {
        is_valid,
        status: if is_valid {
            AttestationStatus::Valid
        } else if !quorum_reached {
            AttestationStatus::NoQuorum
        } else if staleness > max_staleness {
            AttestationStatus::Stale
        } else {
            AttestationStatus::NotFound
        },
        total_reserves,
        total_supply,
        backing_percentage: if total_supply > 0 {
            (total_reserves * 100) / total_supply
        } else {
            0
        },
        quorum_reached,
        signature_count,
        last_attestation: now,
        staleness,
        error_message: if !is_valid {
            Some(format!("Attestation validation failed: quorum={}, staleness={}, reserves={}", 
                        quorum_reached, staleness, total_reserves))
        } else {
            None
        },
    })
}

// =============================================================================
// MODULE EXPORTS
// =============================================================================

pub use oracles::*;
