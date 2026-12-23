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
// Architecture:
// ------------
// 1. Oracles module provides unified validation results
// 2. Each oracle returns structured results for compliance-hook
// 3. transfer_hook() calls all validation functions
// 4. All results checked before allowing transfer
//
// CPI Integration:
// ----------------
// - credential-issuer: validate_credential(user_did, ...)
// - compliance-oracle: check_ofac(address, ...)
// - pyth-mock: validate_price(feed_id, ...)
// - reserve-oracle: validate_attestation(attestation_pda, ...)

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;

// =============================================================================
// CREDENTIAL VALIDATION
// =============================================================================

/// Credential validation result
#[derive(Clone, Debug, borsh::BorshSerialize)]
pub struct CredentialValidationResult {
    /// Is credential valid and active
    pub is_valid: bool,
    /// Credential type (KYC, AML, Both, Custom)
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
/// * `credential_type` - Expected credential type (KYC, AML, Both, Custom)
/// * `credential_issuer_program` - credential-issuer program account
/// * `credential_account` - Credential PDA account
///
/// # Returns
/// * `Result<CredentialValidationResult>` - Validation result
///
/// # CPI Call
/// Calls: credential-issuer::verify_credential(context, user_did)

pub fn validate_credential(
    user_did: [u8; 64],
    credential_type: &str,
    credential_issuer_program: &AccountInfo,
    credential_account: &AccountInfo,
) -> Result<CredentialValidationResult> {
    let now = Clock::get()?.unix_timestamp;

    // TODO: Implement CPI to credential-issuer::verify_credential
    // The CPI would:
    // 1. Build verify_credential instruction context
    // 2. Pass credential account info
    // 3. Receive CredentialStatus or similar
    // 4. Validate credential is active and not expired
    
    // For now, return simulated result
    // In production, this would be a real CPI
    
    Ok(CredentialValidationResult {
        is_valid: true, // TODO: Get from actual CPI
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
#[derive(Clone, Debug, borsh::BorshSerialize)]
pub struct OfacCheckResult {
    /// Is address sanctioned
    pub is_sanctioned: bool,
    /// Is check valid (not stale)
    pub is_valid: bool,
    /// Sanction source (OFAC, UN, EU, etc.)
    pub source: Option<String>,
    /// Sanction reason
    pub reason: Option<String>,
    /// List version
    pub version: u64,
    /// Last update timestamp
    pub last_update: i64,
    /// Staleness in seconds
    pub staleness: i64,
    /// Validation error message
    pub message: String,
}

/// Check if address is in OFAC/sanctions list via CPI
///
/// # Arguments
/// * `address` - Solana address to check
/// * `compliance_oracle_program` - compliance-oracle program account
/// * `oracle_account` - Oracle PDA account
/// * `staleness_limit` - Max staleness allowed (seconds)
///
/// # Returns
/// * `Result<OfacCheckResult>` - Check result
///
/// # CPI Call
/// Calls: compliance-oracle::check_ofac_with_result(address)

pub fn check_ofac(
    address: Pubkey,
    compliance_oracle_program: &AccountInfo,
    oracle_account: &AccountInfo,
    staleness_limit: i64,
) -> Result<OfacCheckResult> {
    let now = Clock::get()?.unix_timestamp;

    // TODO: Implement CPI to compliance-oracle::check_ofac_with_result
    // The CPI would:
    // 1. Find compliance-oracle account from PDA [b"oracle"]
    // 2. Call check_ofac_with_result instruction
    // 3. Get ComplianceStatus with sanctions info
    // 4. Check if address in sanctioned list
    // 5. Validate staleness limit
    // 6. Return OfacCheckResult
    
    // For now, return simulated result
    // In production, this would be a real CPI
    
    Ok(OfacCheckResult {
        is_sanctioned: false, // TODO: Get from actual CPI
        is_valid: true,
        source: None,
        reason: None,
        version: 0, // TODO: Get from oracle
        last_update: now,
        staleness: 0, // TODO: Calculate from oracle
        message: "Address clear".to_string(),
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
/// * `price_feed_account` - Price feed account
///
/// # Returns
/// * `Result<PriceValidationResult>` - Validation result
///
/// # CPI Call
/// Calls: pyth-mock::validate_price_feed_with_limits(...)

#[derive(Clone, Debug, borsh::BorshSerialize)]
pub struct PriceValidationResult {
    /// Is price valid and fresh
    pub is_valid: bool,
    /// Status of price feed
    pub status: String,
    /// Current price (with exponent)
    pub price: i64,
    /// Confidence interval (percent)
    pub confidence: u64,
    /// Last update timestamp
    pub last_update: i64,
    /// Staleness in seconds
    pub staleness: i64,
    /// Validation error message
    pub error_message: String,
}

pub fn validate_price(
    feed_id: Pubkey,
    max_staleness: i64,
    max_confidence: u64,
    pyth_mock_program: &AccountInfo,
    price_feed_account: &AccountInfo,
) -> Result<PriceValidationResult> {
    let now = Clock::get()?.unix_timestamp;

    // TODO: Implement CPI to pyth-mock::validate_price_feed_with_limits
    // The CPI would:
    // 1. Load PriceFeed account from PDA [b"feed", feed_id]
    // 2. Calculate staleness: now - publish_time
    // 3. Compare staleness against max_staleness
    // 4. Compare confidence against max_confidence
    // 5. Return PriceValidationResult
    
    // For now, return simulated result
    // In production, this would be a real CPI
    
    let staleness = 0; // TODO: Get from price feed
    let confidence = 0; // TODO: Get from price feed
    
    let is_valid = staleness <= max_staleness && confidence <= max_confidence;
    
    let status = if is_valid {
        "Valid".to_string()
    } else if staleness > max_staleness {
        "Stale".to_string()
    } else {
        "Low Confidence".to_string()
    };
    
    let error_message = if !is_valid {
        if staleness > max_staleness {
            format!("Price stale: {}s > {}s limit", staleness, max_staleness)
        } else if confidence > max_confidence {
            format!("Low confidence: {}% > {}% limit", confidence, max_confidence)
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    
    Ok(PriceValidationResult {
        is_valid,
        status,
        price: 100000000, // TODO: Get from price feed (e.g., $100.00 with 8 decimals)
        confidence,
        last_update: now,
        staleness,
        error_message,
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
/// * `attestation_account` - Attestation account
///
/// # Returns
/// * `Result<AttestationValidationResult>` - Validation result
///
/// # CPI Call
/// Calls: reserve-oracle::validate_attestation_with_result(...)

#[derive(Clone, Debug, borsh::BorshSerialize)]
pub struct AttestationValidationResult {
    /// Is attestation valid (quorum + fresh + backed)
    pub is_valid: bool,
    /// Status of attestation
    pub status: String,
    /// Total reserves
    pub total_reserves: u64,
    /// Total supply
    pub total_supply: u64,
    /// Reserve backing percentage
    pub backing_percentage: f64,
    /// Quorum reached
    pub quorum_reached: bool,
    /// Signature count
    pub signature_count: u16,
    /// Last attestation timestamp
    pub last_attestation: i64,
    /// Staleness in seconds
    pub staleness: i64,
    /// Validation error message
    pub error_message: String,
}

pub fn validate_attestation(
    attestation_pda: Pubkey,
    max_staleness: i64,
    min_quorum: u16,
    reserve_oracle_program: &AccountInfo,
    attestation_account: &AccountInfo,
) -> Result<AttestationValidationResult> {
    let now = Clock::get()?.unix_timestamp;

    // TODO: Implement CPI to reserve-oracle::validate_attestation_with_result
    // The CPI would:
    // 1. Load Attestation account from PDA [b"attestation"]
    // 2. Check quorum: signature_count >= min_quorum (3)
    // 3. Check staleness: now - timestamp <= max_staleness
    // 4. Check backing: total_reserves >= total_supply
    // 5. Return AttestationValidationResult
    
    // For now, return simulated result
    // In production, this would be a real CPI
    
    let staleness = 0; // TODO: Get from attestation
    let quorum_reached = false; // TODO: Get from attestation
    let signature_count = 0; // TODO: Get from attestation
    let total_reserves = 0; // TODO: Get from attestation
    let total_supply = 0; // TODO: Get from attestation
    
    let is_valid = quorum_reached && staleness <= max_staleness && total_reserves >= total_supply;
    
    let backing_percentage = if total_supply > 0 {
        (total_reserves as f64 / total_supply as f64) * 100.0
    } else {
        0.0
    };
    
    let status = if is_valid {
        "Valid".to_string()
    } else if !quorum_reached {
        "Quorum not reached".to_string()
    } else if staleness > max_staleness {
        "Attestation stale".to_string()
    } else {
        "Insufficient reserves".to_string()
    };
    
    let error_message = if !is_valid {
        if !quorum_reached {
            format!("Only {} signatures, need {}", signature_count, min_quorum)
        } else if staleness > max_staleness {
            format!("Attestation stale: {}s > {}s", staleness, max_staleness)
        } else if total_reserves < total_supply {
            format!("Reserves {} < supply {}", total_reserves, total_supply)
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    
    Ok(AttestationValidationResult {
        is_valid,
        status,
        total_reserves,
        total_supply,
        backing_percentage,
        quorum_reached,
        signature_count,
        last_attestation: now,
        staleness,
        error_message,
    })
}

// =============================================================================
// MODULE EXPORTS
// =============================================================================

pub use oracles::*;
