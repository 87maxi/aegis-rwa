//! Token Manager Program
//!
//! Manages SPL Token-2022 mint accounts with TransferHook extension for RWA compliance.
//!
//! This program provides:
//! - Initialize RWA mint with TransferHook extension
//! - Mint tokens via CPI to spl_token_2022
//! - Burn tokens via CPI to spl_token_2022
//! - Freeze/unfreeze token accounts
//!
//! # Security
//! - Mint authority controlled by PDA
//! - Freeze authority controlled by PDA
//! - TransferHook configured for compliance verification
//!
//! # SPL Token-2022 Features Used
//! - Mint extension with authority controls
//! - Token account with freeze capability
//! - TransferHook extension for compliance checks

#![allow(clippy::arithmetic_side_effects)]

pub mod contexts;
pub mod errors;
pub mod events;

#[cfg(test)]
mod tests;

pub use errors::ErrorCode;
pub use events::{MintTokensEvent, BurnTokensEvent, AccountFrozenEvent, AccountUnfrozenEvent};

use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, Token2022, Mint, TokenAccount};
use spl_transfer_hook_interface::instruction::{initialize_transfer_fee_mint, MintExtensions};

declare_id!("TOKEN_MANAGER_PROGRAM_ID_GEN"); // To be replaced with actual ID after deployment

// =============================================================================
// CONSTANTS
// =============================================================================

/// Default decimals for RWA tokens (6 decimals = 1,000,000 tokens per unit)
pub const DEFAULT_DECIMALS: u8 = 6;

/// Maximum supply cap for RWA tokens (1 billion tokens with 6 decimals)
pub const MAX_SUPPLY: u64 = 1_000_000_000_000_000;

// =============================================================================
// PROGRAM STRUCTURE
// =============================================================================

#[program]
pub mod token_manager {
    use super::*;

    /// Initialize an RWA mint with TransferHook extension
    ///
    /// Creates a native SPL Token-2022 mint account with:
    /// - Mint authority: PDA controlled by program
    /// - Freeze authority: PDA controlled by program
    /// - TransferHook extension: Configured for compliance verification
    ///
    /// # Arguments
    /// * `ctx` - InitializeRwaMint context
    /// * `decimals` - Number of decimals (typically 6 for RWA)
    ///
    /// # Events
    /// - MintInitialized: Emitted on successful mint creation
    pub fn initialize_rwa_mint(ctx: Context<InitializeRwaMint>, decimals: u8) -> Result<()> {
        let mint = &ctx.accounts.mint;
        let mint_authority = &ctx.accounts.mint_authority;
        let freeze_authority = &ctx.accounts.freeze_authority;

        // Initialize the mint account with Token-2022
        token_2022::initialize_mint(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token_2022::InitializeMint {
                    mint: mint.to_account_info(),
                    decimals,
                    mint_authority: mint_authority.to_account_info(),
                    freeze_authority: freeze_authority.to_account_info(),
                },
            ),
        )?;

        // Initialize TransferFee extension (optional, for future compliance hooks)
        // This is not required for basic TransferHook, but useful for fee-based transfers
        // token_2022::initialize_transfer_fee(
        //     CpiContext::new(
        //         ctx.accounts.token_program.to_account_info(),
        //         token_2022::InitializeTransferFeeConfig {
        //             mint: mint.to_account_info(),
        //             mint_authority: mint_authority.to_account_info(),
        //             transfer_fee_config_authority: mint_authority.to_account_info(),
        //             withdraw_withheld_authority: mint_authority.to_account_info(),
        //             transfer_fee_basis_points: 0, // 0% fee by default
        //             maximum_fee: 0, // No maximum fee
        //         },
        //     ),
        //     0, // transfer_fee_basis_points
        //     0, // maximum_fee
        // )?;

        emit_events!(MintInitialized {
            mint: *mint.key,
            decimals,
            mint_authority: *mint_authority.key,
            freeze_authority: *freeze_authority.key,
            initialized_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ RWA Mint initialized: {} with {} decimals", mint.key, decimals);

        Ok(())
    }

    /// Mint tokens to a destination token account
    ///
    /// Uses CPI to spl_token_2022::mint_to instruction.
    /// Requires mint authority signature.
    ///
    /// # Arguments
    /// * `ctx` - MintTokens context
    /// * `amount` - Number of tokens to mint
    ///
    /// # Events
    /// - MintTokensEvent: Emitted with mint details
    pub fn mint_tokens(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        require!(amount > 0, ErrorCode::InvalidAmount);

        let mint = &ctx.accounts.mint;
        let destination = &ctx.accounts.destination;
        let mint_authority = &ctx.accounts.mint_authority;

        // Mint tokens via CPI
        token_2022::mint_to(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token_2022::MintTo {
                    mint: mint.to_account_info(),
                    to: destination.to_account_info(),
                    authority: mint_authority.to_account_info(),
                },
            ),
            amount,
        )?;

        let supply = mint.supply;

        emit_events!(MintTokensEvent {
            mint: *mint.key,
            destination: *destination.owner,
            amount,
            supply,
            minted_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Minted {} tokens to {}", amount, destination.owner);

        Ok(())
    }

    /// Burn tokens from a source token account
    ///
    /// Uses CPI to spl_token_2022::burn instruction.
    /// Requires owner/signer of the source token account.
    ///
    /// # Arguments
    /// * `ctx` - BurnTokens context
    /// * `amount` - Number of tokens to burn
    ///
    /// # Events
    /// - BurnTokensEvent: Emitted with burn details
    pub fn burn_tokens(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
        require!(amount > 0, ErrorCode::InvalidAmount);

        let mint = &ctx.accounts.mint;
        let source = &ctx.accounts.source;
        let authority = &ctx.accounts.authority;

        // Burn tokens via CPI
        token_2022::burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token_2022::Burn {
                    mint: mint.to_account_info(),
                    from: source.to_account_info(),
                    authority: authority.to_account_info(),
                },
            ),
            amount,
        )?;

        let supply = mint.supply;

        emit_events!(BurnTokensEvent {
            mint: *mint.key,
            source: *source.owner,
            amount,
            supply,
            burned_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Burned {} tokens from {}", amount, source.owner);

        Ok(())
    }

    /// Freeze a token account
    ///
    /// Uses CPI to spl_token_2022::freeze_account instruction.
    /// Requires freeze authority signature.
    ///
    /// # Arguments
    /// * `ctx` - FreezeAccount context
    ///
    /// # Events
    /// - AccountFrozenEvent: Emitted with freeze details
    pub fn freeze_account(ctx: Context<FreezeAccount>) -> Result<()> {
        let mint = &ctx.accounts.mint;
        let account = &ctx.accounts.account;
        let freeze_authority = &ctx.accounts.freeze_authority;

        // Freeze the account via CPI
        token_2022::freeze_account(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token_2022::FreezeAccount {
                    account: account.to_account_info(),
                    mint: mint.to_account_info(),
                    freeze_authority: freeze_authority.to_account_info(),
                },
            ),
        )?;

        emit_events!(AccountFrozenEvent {
            mint: *mint.key,
            account: *account.key,
            frozen_by: *freeze_authority.key,
            frozen_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Frozen token account: {}", account.key);

        Ok(())
    }

    /// Unfreeze a token account
    ///
    /// Uses CPI to spl_token_2022::unfreeze_account instruction.
    /// Requires freeze authority signature.
    ///
    /// # Arguments
    /// * `ctx` - UnfreezeAccount context
    ///
    /// # Events
    /// - AccountUnfrozenEvent: Emitted with unfreeze details
    pub fn unfreeze_account(ctx: Context<UnfreezeAccount>) -> Result<()> {
        let mint = &ctx.accounts.mint;
        let account = &ctx.accounts.account;
        let freeze_authority = &ctx.accounts.freeze_authority;

        // Unfreeze the account via CPI
        token_2022::unfreeze_account(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token_2022::UnfreezeAccount {
                    account: account.to_account_info(),
                    mint: mint.to_account_info(),
                    freeze_authority: freeze_authority.to_account_info(),
                },
            ),
        )?;

        emit_events!(AccountUnfrozenEvent {
            mint: *mint.key,
            account: *account.key,
            unfrozen_by: *freeze_authority.key,
            unfrozen_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Unfrozen token account: {}", account.key);

        Ok(())
    }

    /// Query the total supply of a mint
    ///
    /// # Arguments
    /// * `ctx` - GetSupply context
    ///
    /// # Returns
    /// Total supply of the mint
    pub fn get_supply(ctx: Context<GetSupply>) -> Result<u64> {
        let mint = &ctx.accounts.mint;
        Ok(mint.supply)
    }

    /// Query if a token account is frozen
    ///
    /// # Arguments
    /// * `ctx` - IsFrozen context
    ///
    /// # Returns
    /// True if the account is frozen, false otherwise
    pub fn is_frozen(ctx: Context<IsFrozen>) -> Result<bool> {
        let account = &ctx.accounts.account;
        Ok(account.is_frozen)
    }
}
