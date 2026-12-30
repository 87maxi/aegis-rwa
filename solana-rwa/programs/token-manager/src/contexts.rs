//! Token Manager - Account Contexts
//!
//! Account structures and constraints for each instruction

use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use spl_token_2022::state::{Mint, Account};

// =============================================================================
// INITIALIZE RWA MINT CONTEXT
// =============================================================================

/// Context for initialize_rwa_mint instruction
#[derive(Accounts)]
pub struct InitializeRwaMint<'info> {
    /// Mint account to initialize
    #[account(mut)]
    pub mint: Account<'info, Mint>,

    /// Mint authority (will become the PDA authority)
    #[account(signer)]
    pub mint_authority: Signer<'info>,

    /// Freeze authority (will become the PDA authority)
    #[account(signer)]
    pub freeze_authority: Signer<'info>,

    /// Token 2022 program
    pub token_program: Program<'info, Token2022>,

    /// System program
    pub system_program: Program<'info, System>,
}

// =============================================================================
// MINT TOKENS CONTEXT
// =============================================================================

/// Context for mint_tokens instruction
#[derive(Accounts)]
pub struct MintTokens<'info> {
    /// Mint account
    pub mint: Account<'info, Mint>,

    /// Destination token account (will receive minted tokens)
    #[account(mut)]
    pub destination: Account<'info, Account>,

    /// Mint authority (must sign)
    #[account(signer)]
    pub mint_authority: Signer<'info>,

    /// Token 2022 program
    pub token_program: Program<'info, Token2022>,
}

// =============================================================================
// BURN TOKENS CONTEXT
// =============================================================================

/// Context for burn_tokens instruction
#[derive(Accounts)]
pub struct BurnTokens<'info> {
    /// Mint account
    pub mint: Account<'info, Mint>,

    /// Source token account (will burn tokens from)
    #[account(mut)]
    pub source: Account<'info, Account>,

    /// Authority (owner of the source token account)
    #[account(signer)]
    pub authority: Signer<'info>,

    /// Token 2022 program
    pub token_program: Program<'info, Token2022>,
}

// =============================================================================
// FREEZE ACCOUNT CONTEXT
// =============================================================================

/// Context for freeze_account instruction
#[derive(Accounts)]
pub struct FreezeAccount<'info> {
    /// Token account to freeze
    #[account(mut)]
    pub token_account: Account<'info, Account>,

    /// Mint associated with the token account
    pub mint: Account<'info, Mint>,

    /// Freeze authority (must sign)
    #[account(signer)]
    pub freeze_authority: Signer<'info>,

    /// Token 2022 program
    pub token_program: Program<'info, Token2022>,
}

// =============================================================================
// UNFREEZE ACCOUNT CONTEXT
// =============================================================================

/// Context for unfreeze_account instruction
#[derive(Accounts)]
pub struct UnfreezeAccount<'info> {
    /// Token account to thaw
    #[account(mut)]
    pub token_account: Account<'info, Account>,

    /// Mint associated with the token account
    pub mint: Account<'info, Mint>,

    /// Freeze authority (must sign)
    #[account(signer)]
    pub freeze_authority: Signer<'info>,

    /// Token 2022 program
    pub token_program: Program<'info, Token2022>,
}
