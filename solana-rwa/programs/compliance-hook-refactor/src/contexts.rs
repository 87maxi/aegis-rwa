//! Compliance Hook Refactor - Account Contexts
//!
//! This version uses proper Anchor account constraints instead of
//! manual deserialization with try_from_slice.

use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, TokenAccount};
use anchor_spl::token_interface::Token2022;

// =============================================================================
// CONFIG CONTEXTS
// =============================================================================

/// Initialize context
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        seeds = [b"config"],
        bump,
        space = 8 + std::mem::size_of::<crate::states::ConfigAccount>(),
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// UpdateConfig context
#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"config"],
        bump,
        has_one = authority,
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// EmergencyPause context
#[derive(Accounts)]
pub struct EmergencyPause<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump,
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    pub authority: Signer<'info>,
}

/// EmergencyUnpause context
#[derive(Accounts)]
pub struct EmergencyUnpause<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump,
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    pub authority: Signer<'info>,
}

// =============================================================================
// TRANSFER HOOK CONTEXT
// =============================================================================

/// TransferHook context - SPL Token-2022 TransferHook interface
#[derive(Accounts)]
pub struct TransferHook<'info> {
    /// Source token account
    #[account(mut)]
    pub source: Account<'info, TokenAccount>,

    /// Destination token account
    pub destination: Account<'info, TokenAccount>,

    /// Mint of the token
    pub mint: Account<'info, Mint>,

    /// Current owner of the source account
    pub owner: AccountInfo<'info>,

    /// Config account
    #[account(
        seeds = [b"config"],
        bump,
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    /// Sender identity account (for Merkle proof)
    pub sender_identity: AccountInfo<'info>,

    /// Compliance oracle account (for OFAC check)
    pub compliance_oracle: Option<AccountInfo<'info>>,

    /// Token program (SPL Token-2022)
    pub token_program: Program<'info, Token2022>,

    /// System program (required by SPL Token-2022)
    pub system_program: Program<'info, System>,
}
