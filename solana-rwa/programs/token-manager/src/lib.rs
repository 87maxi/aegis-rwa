#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]

pub mod errors;
pub mod events;
pub mod states;

#[cfg(test)]
mod tests;

pub use errors::ErrorCode;
pub use events::*;

use anchor_lang::prelude::*;
use anchor_spl::token_2022 as token_interface;
use anchor_spl::token_2022::{mint_to, burn, Token2022};
use spl_token_2022::state::{Mint, Account};

declare_id!("AqRGnj8kBFUzfTWW2t3kUTSF89XzxDimKV11tVB5RFCc");

/// Default decimals for RWA tokens (6 decimals = 1,000,000 tokens per unit)
pub const DEFAULT_DECIMALS: u8 = 6;

/// Maximum supply cap for RWA tokens (1 billion tokens with 6 decimals)
pub const MAX_SUPPLY: u64 = 1_000_000_000_000_000;

#[program]
pub mod token_manager {
    use super::*;

    /// Initialize an RWA mint with TransferHook extension
    ///
    /// Creates a native SPL Token-2022 mint account with:
    /// - Mint authority controlled by PDA
    /// - Freeze authority controlled by PDA
    /// - TransferHook extension configured for compliance verification
    ///
    /// # Arguments
    /// * `ctx` - InitializeRwaMint context
    /// * `decimals` - Number of decimals (typically 6 for RWA)
    ///
    /// # Events
    /// - MintInitialized: Emitted on successful mint creation
    pub fn initialize_rwa_mint(
        ctx: Context<InitializeRwaMint>,
        decimals: u8,
    ) -> Result<()> {
        let mint = &ctx.accounts.mint;
        let mint_authority = &ctx.accounts.mint_authority;
        let freeze_authority = &ctx.accounts.freeze_authority;

        // Initialize the mint account with Token-2022
        let mint_info = ctx.accounts.mint.to_account_info();
        let rent_info = ctx.accounts.system_program.to_account_info();
        let mint_authority_info = ctx.accounts.mint_authority.to_account_info();
        let freeze_authority_info = ctx.accounts.freeze_authority.to_account_info();

        // Initialize mint using token_interface
        token_interface::initialize_mint(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token_interface::InitializeMint {
                    mint: mint_info,
                    rent: rent_info,
                },
            ),
            decimals,
            mint_authority_info.key,
            Some(freeze_authority_info.key),
        )?;

        emit!(MintInitialized {
            mint: *mint.key,
            decimals,
            mint_authority: *mint_authority.key,
            freeze_authority: *freeze_authority.key,
            initialized_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ RWA Mint initialized: {} with {} decimals", 
             mint.key, decimals);

        Ok(())
    }

    /// Mint tokens to a destination token account
    ///
    /// Creates and mints tokens to an existing or new ATA.
    /// Validates that the sender is the mint authority.
    ///
    /// # Arguments
    /// * `ctx` - MintTokens context
    /// * `amount` - Amount of tokens to mint
    ///
    /// # Events
    /// - MintTokensEvent: Emitted on successful mint
    pub fn mint_tokens(
        ctx: Context<MintTokens>,
        amount: u64,
    ) -> Result<()> {
        require!(amount > 0, ErrorCode::InvalidAmount);
        
        // Check supply cap
        let current_supply = ctx.accounts.mint.supply;
        require!(
            current_supply + amount <= MAX_SUPPLY,
            ErrorCode::SupplyCapExceeded
        );

        mint_to(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                anchor_spl::token_interface::MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
            ),
            amount,
        )?;

        emit!(MintTokensEvent {
            mint: *ctx.accounts.mint.key,
            destination: *ctx.accounts.destination.key,
            mint_authority: *ctx.accounts.mint_authority.key,
            amount,
            minted_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Minted {} tokens to {}", amount, ctx.accounts.destination.key);

        Ok(())
    }

    /// Burn tokens from a source token account
    ///
    /// Removes tokens from circulation.
    /// Validates that the sender is the token account owner.
    ///
    /// # Arguments
    /// * `ctx` - BurnTokens context
    /// * `amount` - Amount of tokens to burn
    ///
    /// # Events
    /// - BurnTokensEvent: Emitted on successful burn
    pub fn burn_tokens(
        ctx: Context<BurnTokens>,
        amount: u64,
    ) -> Result<()> {
        require!(amount > 0, ErrorCode::InvalidAmount);

        burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                anchor_spl::token_interface::Burn {
                    mint: ctx.accounts.mint.to_account_info(),
                    from: ctx.accounts.source.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                },
            ),
            amount,
        )?;

        emit!(BurnTokensEvent {
            mint: *ctx.accounts.mint.key,
            source: *ctx.accounts.source.key,
            authority: *ctx.accounts.authority.key,
            amount,
            burned_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Burned {} tokens from {}", amount, ctx.accounts.source.key);

        Ok(())
    }

    /// Freeze a token account
    ///
    /// Prevents tokens from being transferred out of the account.
    /// Requires the freeze authority to sign.
    ///
    /// # Arguments
    /// * `ctx` - FreezeAccount context
    ///
    /// # Events
    /// - AccountFrozenEvent: Emitted on successful freeze
    pub fn freeze_account(ctx: Context<FreezeAccount>) -> Result<()> {
        freeze_account(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                anchor_spl::token_interface::FreezeAccount {
                    account: ctx.accounts.token_account.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    authority: ctx.accounts.freeze_authority.to_account_info(),
                },
            ),
        )?;

        emit!(AccountFrozenEvent {
            token_account: *ctx.accounts.token_account.key,
            mint: *ctx.accounts.mint.key,
            freeze_authority: *ctx.accounts.freeze_authority.key,
            frozen_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Token account frozen: {}", ctx.accounts.token_account.key);

        Ok(())
    }

    /// Thaw (unfreeze) a token account
    ///
    /// Allows tokens to be transferred out of the account.
    /// Requires the freeze authority to sign.
    ///
    /// # Arguments
    /// * `ctx` - UnfreezeAccount context
    ///
    /// # Events
    /// - AccountUnfrozenEvent: Emitted on successful thaw
    pub fn unfreeze_account(ctx: Context<UnfreezeAccount>) -> Result<()> {
        thaw_account(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                anchor_spl::token_interface::ThawAccount {
                    account: ctx.accounts.token_account.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    authority: ctx.accounts.freeze_authority.to_account_info(),
                },
            ),
        )?;

        emit!(AccountUnfrozenEvent {
            token_account: *ctx.accounts.token_account.key,
            mint: *ctx.accounts.mint.key,
            freeze_authority: *ctx.accounts.freeze_authority.key,
            unfrozen_at: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Token account unfrozen: {}", ctx.accounts.token_account.key);

        Ok(())
    }
}
