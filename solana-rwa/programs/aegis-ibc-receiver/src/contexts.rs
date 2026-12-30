//! Aegis IBC Receiver - Account Contexts

use anchor_lang::prelude::*;
use anchor_lang::solana_program::hash::Hash;
use std::collections::HashMap;

declare_id!("E4x5K8mPqJ7nV2wH3fG9bR1cT6yL4uN8sD2aF5hM9xWz");

/// State account for IBC receiver
#[account]
pub struct State {
    /// Last packet nonce (replay protection)
    pub last_packet_nonce: u64,
    /// Last merkle root received
    pub last_merkle_root: [u8; 32],
    /// Last merkle root update timestamp
    pub last_merkle_update: i64,
    /// Last reserve attestation ID
    pub last_attestation_id: String,
    /// Last attestation timestamp
    pub last_attestation_time: i64,
    /// Pending queries map (query_id -> QueryStatus)
    pub pending_queries: HashMap<String, QueryStatus>,
    /// Bump seed
    pub bump: u8,
}

impl State {
    pub fn new(bump: u8) -> Self {
        Self {
            last_packet_nonce: 0,
            last_merkle_root: [0u8; 32],
            last_merkle_update: 0,
            last_attestation_id: String::new(),
            last_attestation_time: 0,
            pending_queries: HashMap::default(),
            bump,
        }
    }
}

#[derive(Clone, Debug, AnchorSerialize, AnchorDeserialize)]
pub struct QueryStatus {
    pub is_valid: bool,
    pub reason: String,
    pub timestamp: i64,
    pub resolved: bool,
}

/// Config account for IBC receiver
#[account]
pub struct Config {
    /// Authority (can update relayer)
    pub authority: Pubkey,
    /// Relayer authority (can receive packets)
    pub relayer_authority: Pubkey,
    /// Last packet timestamp
    pub last_packet_timestamp: i64,
    /// Bump seed
    pub bump: u8,
}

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

    /// System program
    #[account(mut)]
    pub system_program: Program<'info, System>,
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

    /// System program
    #[account(mut)]
    pub system_program: Program<'info, System>,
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

    /// System program
    #[account(mut)]
    pub system_program: Program<'info, System>,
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
    pub authority: Signer<'info>,

    /// System program
    #[account(mut)]
    pub system_program: Program<'info, System>,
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
    #[account(mut)]
    pub system_program: Program<'info, System>,
}
