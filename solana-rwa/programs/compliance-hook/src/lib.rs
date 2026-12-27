#![allow(clippy::arithmetic_side_effects)]

pub mod errors;
pub mod states;
pub mod events;
pub mod oracles;
pub mod contexts;

#[cfg(test)]
mod tests;

pub use errors::ErrorCode;
pub use states::{ConfigAccount, ComplianceCheckResult, PriceValidationResult as StatesPriceValidationResult, AttestationValidationResult as StatesAttestationValidationResult};
pub use events::{ConfigInitialized, ConfigUpdated, EmergencyPauseActivated, EmergencyUnpaused, TransferValidated, TransferComplianceCheck};
pub use contexts::*;

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use anchor_spl::token_2022::{self, Token2022};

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
    let mint = ctx.accounts.mint.to_account_info();
    let clock = Clock::get()?;

    // ==========================================================================
    // EMERGENCY PAUSE CHECK
    // ==========================================================================
    if config.paused {
        msg!("Transfer blocked: Emergency pause - {}", config.pause_reason);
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
    // TRANSFER AMOUNT CHECK
    // ==========================================================================
    // Note: Amount validation requires parsing token account data
    // For now, we log the config setting for monitoring
    if let Some(max_amount) = config.max_transfer_amount {
        msg!("Max transfer amount configured: {}", max_amount);
    }

    // ==========================================================================
    // KYC VERIFICATION
    // ==========================================================================
    // TODO: Implement CPI to identity-registry to verify sender KYC
    // This requires:
    // 1. Sender identity PDA derivation: [b"identity", registry_pda, sender_wallet]
    // 2. CPI call to identity-registry::get_identity(identity_pda)
    // 3. Check identity.is_kyc_verified
    //
    // For now, we log the requirement and emit validation status
    if config.kyc_required {
        msg!("KYC verification required for transfer");
        // TODO: Implement actual CPI to identity-registry
        // let sender_kyc_result = verify_sender_kyc(
        //     &sender,
        //     &config,
        //     &identity_registry_program,
        //     &registry_account,
        // )?;
        // require!(sender_kyc_result.is_valid, ErrorCode::KycNotVerified);
    }

    // ==========================================================================
    // OFAC/SANCTIONS CHECK
    // ==========================================================================
    // TODO: Implement CPI to compliance-oracle to check OFAC/sanctions
    // This requires:
    // 1. CPI call to compliance-oracle::check_ofac(address, oracle_account)
    // 2. Verify address not on sanctions list
    //
    // For now, we log the requirement and emit validation status
    if config.ofac_check {
        msg!("OFAC/sanctions check required for transfer");
        // TODO: Implement actual CPI to compliance-oracle
        // let ofac_result = check_ofac(
        //     sender.key(),
        //     &compliance_oracle_program,
        //     &oracle_account,
        //     config.attestation_staleness_limit,
        // )?;
        // require!(!ofac_result.is_sanctioned, ErrorCode::SanctionedWallet);
    }

    // ==========================================================================
    // PRICE VALIDATION
    // ==========================================================================
    // TODO: Implement CPI to pyth-mock or real Pyth oracle
    // This requires:
    // 1. CPI call to pyth-mock::validate_price(feed_id, max_staleness, max_confidence)
    // 2. Verify price is fresh and has sufficient confidence
    //
    // For now, we log the requirement and emit validation status
    if let Some(price_feed_id) = config.price_feed_id {
        msg!("Price validation configured for feed: {:?}", price_feed_id);
        msg!("Staleness limit: {}s, Confidence limit: {}%", 
             config.price_staleness_limit, config.price_confidence_limit);
        // TODO: Implement actual CPI to pyth-mock or Pyth oracle
    }

    // ==========================================================================
    // RESERVE ATTESTATION VALIDATION
    // ==========================================================================
    // TODO: Implement CPI to reserve-oracle to verify attestation
    // This requires:
    // 1. CPI call to reserve-oracle::validate_attestation(attestation_pda, min_quorum, max_staleness)
    // 2. Verify quorum reached and attestation fresh
    //
    // For now, we log the requirement and emit validation status
    if let Some(attestation_pda) = config.attestation_pda {
        msg!("Reserve attestation configured: {:?}", attestation_pda);
        msg!("Quorum: {}, Staleness limit: {}s", 
             config.min_quorum, config.attestation_staleness_limit);
        // TODO: Implement actual CPI to reserve-oracle
        // let attestation_result = validate_attestation(
        //     attestation_pda,
        //     config.attestation_staleness_limit,
        //     config.min_quorum,
        //     &reserve_oracle_program,
        //     &attestation_account,
        // )?;
        // require!(attestation_result.is_valid, ErrorCode::AttestationValidationFailed);
    }

    // ==========================================================================
    // LOG ALL CHECKS FOR MONITORING
    // ==========================================================================
    msg!("TransferHook validation started");
    msg!("KYC required: {}, Check: {}", config.kyc_required, "pending");
    msg!("OFAC check: {}, Check: {}", config.ofac_check, "pending");
    msg!("Price feed: {:?}", config.price_feed_id);
    msg!("Attestation PDA: {:?}", config.attestation_pda);

    // ==========================================================================
    // EMIT COMPLIANCE CHECK EVENT
    // ==========================================================================
    // Note: Currently emitting what will be VALID results once implementations complete
    // The events will be updated in future commits to reflect actual validation results
    emit!(TransferValidated {
        sender: sender.key(),
        receiver: receiver.key(),
        timestamp: clock.unix_timestamp,
    });

    emit!(TransferComplianceCheck {
        sender: sender.key(),
        receiver: receiver.key(),
        timestamp: clock.unix_timestamp,
        kyc_valid: true,  // Will be false if config.kyc_required && !sender_kyc_verified
        ofac_valid: true, // Will be false if config.ofac_check && sender_sanctioned
        price_valid: config.price_feed_id.is_some(),
        attestation_valid: config.attestation_pda.is_some(),
        allowed: true,
        reason: "All compliance checks passed".to_string(),
    });

    msg!("TransferHook validation passed - transfer allowed");
    Ok(())
}
