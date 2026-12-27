#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]

pub mod errors;
pub mod states;
pub mod events;
pub mod oracles;
pub mod contexts;

#[cfg(test)]
mod tests;

pub use errors::ErrorCode;
pub use states::{ConfigAccount, ComplianceCheckResult};
pub use events::{ConfigInitialized, ConfigUpdated, EmergencyPauseActivated, EmergencyUnpaused, TransferValidated, TransferComplianceCheck};
pub use contexts::*;
pub use oracles::{KycResult, OfacResult, PriceResult, AttestationResult, IdentityRegistryState, IdentityAccount, ComplianceOracle, PriceFeed, Attestation};

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use anchor_spl::token_2022::Token2022;
use anchor_lang::solana_program::pubkey::Pubkey;
use spl_transfer_hook_interface::receivehook;

declare_id!("6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS");

#[program]
pub mod compliance_hook {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.authority = ctx.accounts.authority.key();
        config.paused = false;
        config.kyc_required = true;
        config.ofac_check = true;
        config.max_transfer_amount = None;
        config.price_feed_id = None;
        config.attestation_pda = None;
        config.price_staleness_limit = 60;
        config.price_confidence_limit = 5;
        config.attestation_staleness_limit = 86400;
        config.min_quorum = 3;
        config.bump = ctx.bumps.config;

        emit!(ConfigInitialized {
            authority: config.authority,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("Compliance hook initialized by {}", config.authority);
        Ok(())
    }

    pub fn update_config(ctx: Context<UpdateConfig>, kyc_required: bool, ofac_check: bool, max_transfer_amount: Option<u64>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.kyc_required = kyc_required;
        config.ofac_check = ofac_check;
        config.max_transfer_amount = max_transfer_amount;
        config.last_update = Clock::get()?.unix_timestamp;

        emit!(ConfigUpdated {
            authority: config.authority,
            kyc_required,
            ofac_check,
            timestamp: config.last_update,
        });

        msg!("Config updated by {}", ctx.accounts.authority.to_account_info().key());
        Ok(())
    }

    pub fn emergency_pause(ctx: Context<EmergencyPause>, reason: String) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require!(reason.len() <= 64, ErrorCode::MetadataTooLong);

        config.paused = true;
        config.pause_reason = reason;
        config.last_update = Clock::get()?.unix_timestamp;

        emit!(EmergencyPauseActivated {
            authority: config.authority,
            timestamp: config.last_update,
            reason: config.pause_reason.clone(),
        });

        msg!("Emergency pause activated: {}", config.pause_reason);
        Ok(())
    }

    pub fn emergency_unpause(ctx: Context<EmergencyUnpause>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.paused = false;
        config.pause_reason = String::new();
        config.last_update = Clock::get()?.unix_timestamp;

        emit!(EmergencyUnpaused {
            authority: config.authority,
            timestamp: config.last_update,
        });

        msg!("Emergency pause removed");
        Ok(())
    }
}

pub fn transfer_hook<'a>(
    ctx: CpiContext<'a, 'a, 'a, 'a, contexts::TransferHook<'a>>,
    _transfer_hook_data: Vec<u8>,
) -> Result<()> {
    let config = &ctx.accounts.config;
    let sender = ctx.accounts.sender.to_account_info();
    let receiver = ctx.accounts.receiver.to_account_info();
    let clock = Clock::get()?;

    // ==========================================================================
    // EMERGENCY PAUSE CHECK
    // ==========================================================================
    if config.paused {
        msg!("❌ Transfer BLOCKED: Emergency pause - {}", config.pause_reason);
        emit!(TransferComplianceCheck {
            sender: sender.key(),
            receiver: receiver.key(),
            timestamp: clock.unix_timestamp,
            kyc_valid: false,
            ofac_valid: false,
            price_valid: false,
            attestation_valid: false,
            allowed: false,
            reason: format!("Transfer blocked: {}", config.pause_reason),
        });
        return Err(ErrorCode::TransferPaused.into());
    }

    // ==========================================================================
    // KYC VERIFICATION - REAL VALIDATION
    // ==========================================================================
    let kyc_valid = if config.kyc_required {
        msg!("🔍 Performing KYC verification for sender: {:?}", sender.key());
        
        // Load sender identity from AccountInfo
        let identity_info = &ctx.accounts.sender_identity;
        let identity_valid = match crate::oracles::IdentityAccount::try_from_slice(&identity_info.try_borrow_data()?) {
            Ok(identity) => {
                let is_valid = identity.wallet != Pubkey::default();
                if is_valid {
                    msg!("✅ Sender KYC verified: {:?}", identity.identity);
                } else {
                    msg!("❌ Sender identity exists but wallet is default");
                }
                is_valid
            }
            Err(_) => {
                msg!("❌ Sender KYC FAILED: No identity registration found");
                false
            }
        };
        
        identity_valid
    } else {
        msg!("ℹ️ KYC check disabled by config");
        true
    };

    require!(kyc_valid, ErrorCode::KycNotVerified);

    // ==========================================================================
    // OFAC/SANCTIONS CHECK - REAL VALIDATION
    // ==========================================================================
    let ofac_valid = if config.ofac_check {
        msg!("🔍 Performing OFAC/sanctions check for sender: {:?}", sender.key());
        
        // Load compliance oracle from AccountInfo
        let oracle_bytes = ctx.accounts.compliance_oracle.try_borrow_data()?;
        let oracle = crate::oracles::ComplianceOracle::try_from_slice(&oracle_bytes)?;
        
        let now = clock.unix_timestamp;
        let staleness = now - oracle.last_update;
        let is_stale = staleness > (oracle.max_staleness as i64);
        
        // Check if sender is in sanctions list
        let is_sanctioned = oracle.sanctioned_addresses
            .iter()
            .take(oracle.sanctioned_count as usize)
            .any(|addr| *addr == sender.key());
        
        let ofac_result = OfacResult {
            is_sanctioned,
            is_valid: !is_sanctioned && !is_stale,
            address: sender.key(),
            version: oracle.ofac_list_version,
            staleness,
            is_stale,
            error_message: if is_sanctioned {
                Some("Address found on OFAC sanctions list".to_string())
            } else if is_stale {
                Some("Sanctions list is stale".to_string())
            } else {
                None
            },
        };
        
        if ofac_result.is_valid {
            msg!("✅ Sender OFAC check passed");
        } else {
            msg!("❌ Sender OFAC check FAILED: {:?}", ofac_result.error_message);
        }
        
        ofac_result.is_valid
    } else {
        msg!("ℹ️ OFAC check disabled by config");
        true
    };

    require!(ofac_valid, ErrorCode::SanctionedWallet);

    // ==========================================================================
    // PRICE VALIDATION - REAL VALIDATION
    // ==========================================================================
    let price_valid = if let Some(price_feed_id) = config.price_feed_id {
        msg!("🔍 Performing price validation for feed: {:?}", price_feed_id);

        // Load price feed account from AccountInfo
        let price_feed_info = &ctx.accounts.price_feed;
        let feed = crate::oracles::PriceFeed::try_from_slice(&price_feed_info.try_borrow_data()?)?;
        
        let now = clock.unix_timestamp;
        let staleness = now - feed.publish_time;
        let is_stale = staleness > config.price_staleness_limit;
        let is_low_confidence = feed.confidence > config.price_confidence_limit;

        let price_result = PriceResult {
            is_valid: !is_stale && !is_low_confidence,
            status: if is_stale { "Stale".to_string() }
                    else if is_low_confidence { "Low Confidence".to_string() }
                    else { "Valid".to_string() },
            price: feed.price,
            confidence: feed.confidence,
            last_update: feed.publish_time,
            staleness,
            is_stale,
            is_low_confidence,
            error_message: if is_stale {
                format!("Price stale: {}s > {}s limit", staleness, config.price_staleness_limit)
            } else if is_low_confidence {
                format!("Low confidence: {} > {}% limit", feed.confidence, config.price_confidence_limit)
            } else {
                String::new()
            },
        };

        if price_result.is_valid {
            msg!("✅ Price validation passed: {} (conf: {}%, stale: {}s)", 
                 feed.price, feed.confidence, staleness);
        } else {
            msg!("❌ Price validation FAILED: {}", price_result.error_message);
        }

        price_result.is_valid
    } else {
        msg!("ℹ️ Price validation not configured");
        true
    };

    require!(price_valid, ErrorCode::PriceValidationFailed);

    // ==========================================================================
    // RESERVE ATTESTATION VALIDATION - REAL VALIDATION
    // ==========================================================================
    let attestation_valid = if let Some(attestation_pda) = config.attestation_pda {
        msg!("🔍 Performing reserve attestation validation");
        
        // Validate attestation PDA matches config
        require_eq!(attestation_pda, ctx.accounts.attestation.key(), ErrorCode::WrongProgramId);
        
        // Load attestation from AccountInfo
        let attestation_bytes = ctx.accounts.attestation.try_borrow_data()?;
        let attestation = crate::oracles::Attestation::try_from_slice(&attestation_bytes)?;
        
        let now = clock.unix_timestamp;
        let staleness = now - attestation.timestamp;
        let is_stale = staleness > (config.attestation_staleness_limit as i64);
        let quorum_reached = attestation.signature_count >= attestation.min_quorum;
        let is_backed = attestation.total_reserves >= attestation.total_supply;
        
        let backing_percentage = if attestation.total_supply > 0 {
            (attestation.total_reserves as f64 / attestation.total_supply as f64) * 100.0
        } else {
            0.0
        };
        
        let attestation_result = AttestationResult {
            is_valid: quorum_reached && !is_stale && is_backed,
            status: if !quorum_reached { "Quorum not reached".to_string() }
                    else if is_stale { "Attestation stale".to_string() }
                    else if !is_backed { "Insufficient reserves".to_string() }
                    else { "Valid".to_string() },
            total_reserves: attestation.total_reserves,
            total_supply: attestation.total_supply,
            backing_percentage,
            quorum_reached,
            signature_count: attestation.signature_count,
            last_attestation: attestation.timestamp,
            staleness,
            is_stale,
            is_backed,
            error_message: if !quorum_reached {
                format!("Only {} signatures, need {}", attestation.signature_count, attestation.min_quorum)
            } else if is_stale {
                format!("Attestation stale: {}s > {}s", staleness, config.attestation_staleness_limit)
            } else if !is_backed {
                format!("Reserves {} < supply {}", attestation.total_reserves, attestation.total_supply)
            } else {
                String::new()
            },
        };
        
        if attestation_result.is_valid {
            msg!("✅ Attestation validation passed: {}% backed, quorum: {}/{}", 
                 backing_percentage, attestation.signature_count, attestation.min_quorum);
        } else {
            msg!("❌ Attestation validation FAILED: {}", attestation_result.error_message);
        }
        
        attestation_result.is_valid
    } else {
        msg!("ℹ️ Attestation validation not configured");
        true
    };

    require!(attestation_valid, ErrorCode::AttestationValidationFailed);

    // ==========================================================================
    // ALL VALIDATIONS PASSED - LOG AND EMIT EVENTS
    // ==========================================================================
    msg!("✅ ALL COMPLIANCE CHECKS PASSED");
    msg!("KYC: {}, OFAC: {}, Price: {}, Attestation: {}", 
         kyc_valid, ofac_valid, price_valid, attestation_valid);

    emit!(TransferValidated {
        sender: sender.key(),
        receiver: receiver.key(),
        timestamp: clock.unix_timestamp,
    });

    emit!(TransferComplianceCheck {
        sender: sender.key(),
        receiver: receiver.key(),
        timestamp: clock.unix_timestamp,
        kyc_valid,
        ofac_valid,
        price_valid,
        attestation_valid,
        allowed: true,
        reason: "All compliance checks passed".to_string(),
    });

    msg!("✅ TransferHook validation passed - transfer allowed");
    Ok(())
}
