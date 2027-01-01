//! Aegis IBC Receiver - Account Contexts

use anchor_lang::prelude::*;
use crate::states::{State, Config};

// =============================================================================
// CONTEXT DEFINITIONS
// =============================================================================

/// Receive merkle root update context
#[derive(Accounts)]
pub struct ReceiveMerkleRootUpdate<'info> {
    /// State account
    #[account(
        mut,
        seeds = [b"ibc_state"],
        bump,
    )]
    pub state: Account<'info, State>,

    /// Config account
    #[account(
        seeds = [b"ibc_config"],
        bump,
    )]
    pub config: Account<'info, Config>,

    /// Relayer authority (signs packets)
    #[account(constraint = relayer_authority.key() == config.relayer_authority)]
    pub relayer_authority: Signer<'info>,
}

/// Receive compliance response context
#[derive(Accounts)]
pub struct ReceiveComplianceResponse<'info> {
    /// State account
    #[account(
        mut,
        seeds = [b"ibc_state"],
        bump,
    )]
    pub state: Account<'info, State>,

    /// Config account
    #[account(
        seeds = [b"ibc_config"],
        bump,
    )]
    pub config: Account<'info, Config>,

    /// Relayer authority
    #[account(constraint = relayer_authority.key() == config.relayer_authority)]
    pub relayer_authority: Signer<'info>,
}

/// Receive reserve attestation context
#[derive(Accounts)]
pub struct ReceiveReserveAttestation<'info> {
    /// State account
    #[account(
        mut,
        seeds = [b"ibc_state"],
        bump,
    )]
    pub state: Account<'info, State>,

    /// Config account
    #[account(
        seeds = [b"ibc_config"],
        bump,
    )]
    pub config: Account<'info, Config>,

    /// Relayer authority
    #[account(constraint = relayer_authority.key() == config.relayer_authority)]
    pub relayer_authority: Signer<'info>,
}

/// Update relayer authority context
#[derive(Accounts)]
pub struct UpdateRelayerAuthority<'info> {
    /// Config account
    #[account(
        mut,
        seeds = [b"ibc_config"],
        bump,
    )]
    pub config: Account<'info, Config>,

    /// Authority (can update relayer)
    #[account(constraint = authority.key() == config.authority)]
    pub authority: Signer<'info>,
}

/// Initialize IBC receiver context
#[derive(Accounts)]
pub struct Initialize<'info> {
    /// Config account
    #[account(
        init,
        payer = payer,
        seeds = [b"ibc_config"],
        bump,
        space = 8 + std::mem::size_of::<Config>(),
    )]
    pub config: Account<'info, Config>,

    /// State account
    #[account(
        init,
        payer = payer,
        seeds = [b"ibc_state"],
        bump,
        space = 8 + std::mem::size_of::<State>(),
    )]
    pub state: Account<'info, State>,

    /// Payer
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Authority
    pub authority: Signer<'info>,

    /// System program
    pub system_program: Program<'info, System>,
}
