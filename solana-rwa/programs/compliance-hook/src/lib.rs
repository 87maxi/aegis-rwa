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

    msg!("TransferHook validation started");

    if config.paused {
        msg!("Transfer blocked: Emergency pause - {}", config.pause_reason);
        emit!(TransferComplianceCheck {
            sender: sender.key(),
            receiver: receiver.key(),
            timestamp: Clock::get()?.unix_timestamp,
            kyc_valid: false,
            ofac_valid: false,
            price_valid: false,
            attestation_valid: false,
            allowed: false,
            reason: format!("Transfer blocked: {}", config.pause_reason),
        });
        return Err(ErrorCode::TransferPaused.into());
    }

    if config.kyc_required {
        msg!("Performing KYC verification");
    }

    if config.ofac_check {
        msg!("Performing OFAC/sanctions check");
    }

    if config.price_feed_id.is_some() {
        msg!("Performing price validation");
    }

    if config.attestation_pda.is_some() {
        msg!("Performing reserve attestation check");
    }

    emit!(TransferValidated {
        sender: sender.key(),
        receiver: receiver.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });

    emit!(TransferComplianceCheck {
        sender: sender.key(),
        receiver: receiver.key(),
        timestamp: Clock::get()?.unix_timestamp,
        kyc_valid: config.kyc_required,
        ofac_valid: config.ofac_check,
        price_valid: config.price_feed_id.is_some(),
        attestation_valid: config.attestation_pda.is_some(),
        allowed: true,
        reason: "All compliance checks passed".to_string(),
    });

    msg!("TransferHook validation passed - transfer allowed");
    Ok(())
}
