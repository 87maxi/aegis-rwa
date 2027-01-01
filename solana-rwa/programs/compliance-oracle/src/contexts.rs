// =============================================================================
// COMPLIANCE ORACLE - Account Contexts
// =============================================================================

use anchor_lang::prelude::*;
use crate::states::ComplianceOracle;
use crate::states::MAX_SANCTIONED;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        seeds = [b"oracle"],
        bump,
        payer = payer,
        // Reduced space for 10 Pubkeys = 80 bytes + headers
        space = 8 + 32 + 8 + 1 + 1 + 8 + 1 + 80
    )]
    pub oracle: Account<'info, ComplianceOracle>,

    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Authority account info - validated through seeds in other operations
    pub authority: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateOFAC<'info> {
    #[account(
        mut,
        seeds = [b"oracle"],
        bump
    )]
    pub oracle: Account<'info, ComplianceOracle>,

    #[account(constraint = authority.key() == oracle.authority)]
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct TogglePEP<'info> {
    #[account(
        mut,
        seeds = [b"oracle"],
        bump
    )]
    pub oracle: Account<'info, ComplianceOracle>,

    #[account(constraint = authority.key() == oracle.authority)]
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct GetStatus<'info> {
    #[account(
        seeds = [b"oracle"],
        bump
    )]
    pub oracle: Account<'info, ComplianceOracle>,

    /// CHECK: Required for validation constraint
    pub authority: AccountInfo<'info>,
}

/// Check if address is sanctioned (separate function to reduce stack usage)
#[inline(never)]
pub fn is_address_sanctioned(oracle: &ComplianceOracle, address: Pubkey) -> bool {
    let count = oracle.sanctioned_count as usize;
    for i in 0..count.min(MAX_SANCTIONED) {
        if oracle.sanctioned_addresses[i] == address {
            return true;
        }
    }
    false
}
