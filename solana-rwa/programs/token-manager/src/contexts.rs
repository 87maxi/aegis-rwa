//! Token Manager - Account Contexts
//!
//! Account structures and constraints for each instruction

use anchor_lang::prelude::*;
use anchor_spl::token_2022::{Token2022, Mint, TokenAccount};

// =============================================================================
// INITIALIZE RWA MINT CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct InitializeRwaMint<'info> {
    /// The mint account to initialize
    #[account(
        init,
        payer = payer,
        seeds = [b"mint", authority.key().as_ref()],
        bump,
        token_program = token_2022::ID,
    )]
    pub mint: Account<'info, Mint>,

    /// PDA authority that controls the mint
    /// Seeds: [b"mint_authority"]
    #[account(
        seeds = [b"mint_authority"],
        bump,
    )]
    pub mint_authority: Signer<'info>,

    /// PDA authority that controls freezing
    /// Seeds: [b"freeze_authority"]
    #[account(
        seeds = [b"freeze_authority"],
        bump,
    )]
    pub freeze_authority: Signer<'info>,

    /// Payer for rent exemption
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Token-2022 program
    pub token_program: Program<'info, Token2022>,

    /// System program
    pub system_program: Program<'info, System>,
}

// =============================================================================
// MINT TOKENS CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct MintTokens<'info> {
    /// The mint account
    #[account(
        seeds = [b"mint", mint_authority.key().as_ref()],
        bump,
    )]
    pub mint: Account<'info, Mint>,

    /// Destination token account for minted tokens
    #[account(
        mut,
        token_program = token_2022::ID,
    )]
    pub destination: InterfaceAccount<'info, TokenAccount>,

    /// Mint authority PDA
    #[account(
        seeds = [b"mint_authority"],
        bump,
    )]
    pub mint_authority: Signer<'info>,

    /// Token-2022 program
    pub token_program: Program<'info, Token2022>,
}

// =============================================================================
// BURN TOKENS CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct BurnTokens<'info> {
    /// The mint account
    #[account(
        seeds = [b"mint", mint_authority.key().as_ref()],
        bump,
    )]
    pub mint: Account<'info, Mint>,

    /// Source token account to burn from
    #[account(
        mut,
        token_program = token_2022::ID,
    )]
    pub source: InterfaceAccount<'info, TokenAccount>,

    /// Authority of the source token account (owner or delegate)
    #[account(signer)]
    pub authority: Signer<'info>,

    /// Mint authority PDA (for events, not used in CPI)
    #[account(
        seeds = [b"mint_authority"],
        bump,
    )]
    pub mint_authority: Signer<'info>,

    /// Token-2022 program
    pub token_program: Program<'info, Token2022>,
}

// =============================================================================
// FREEZE ACCOUNT CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct FreezeAccount<'info> {
    /// The mint account
    #[account(
        seeds = [b"mint", freeze_authority.key().as_ref()],
        bump,
    )]
    pub mint: Account<'info, Mint>,

    /// Token account to freeze
    #[account(mut)]
    pub account: InterfaceAccount<'info, TokenAccount>,

    /// Freeze authority PDA
    #[account(
        seeds = [b"freeze_authority"],
        bump,
    )]
    pub freeze_authority: Signer<'info>,

    /// Token-2022 program
    pub token_program: Program<'info, Token2022>,
}

// =============================================================================
// UNFREEZE ACCOUNT CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct UnfreezeAccount<'info> {
    /// The mint account
    #[account(
        seeds = [b"mint", freeze_authority.key().as_ref()],
        bump,
    )]
    pub mint: Account<'info, Mint>,

    /// Token account to unfreeze
    #[account(mut)]
    pub account: InterfaceAccount<'info, TokenAccount>,

    /// Freeze authority PDA
    #[account(
        seeds = [b"freeze_authority"],
        bump,
    )]
    pub freeze_authority: Signer<'info>,

    /// Token-2022 program
    pub token_program: Program<'info, Token2022>,
}

// =============================================================================
// GET SUPPLY CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct GetSupply<'info> {
    /// The mint account
    #[account(
        seeds = [b"mint", mint_authority.key().as_ref()],
        bump,
    )]
    pub mint: Account<'info, Mint>,

    /// Mint authority PDA (for validation)
    #[account(
        seeds = [b"mint_authority"],
        bump,
    )]
    pub mint_authority: Signer<'info>,
}

// =============================================================================
// IS FROZEN CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct IsFrozen<'info> {
    /// Token account to check
    pub account: InterfaceAccount<'info, TokenAccount>,
}
