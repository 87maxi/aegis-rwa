//! RWA AMM - States

use anchor_lang::prelude::*;

/// Pool account representing a trading pair
#[account]
pub struct Pool {
    /// Token A mint address
    pub token_a: Pubkey,
    /// Token B mint address
    pub token_b: Pubkey,
    /// Token A vault address
    pub token_a_vault: Pubkey,
    /// Token B vault address
    pub token_b_vault: Pubkey,
    /// Fee tier in basis points (1-1000)
    pub fee_bps: u16,
    /// Total liquidity in LP tokens
    pub liquidity_supply: u64,
    /// Current price (token_a / token_b, scaled by 1e9)
    pub current_price: u128,
    /// Token A balance in vault
    pub token_a_balance: u64,
    /// Token B balance in vault
    pub token_b_balance: u64,
    /// Pool timestamp
    pub timestamp: i64,
    /// Optional pause authority
    pub pause_authority: Option<Pubkey>,
    /// Is pool paused
    pub paused: bool,
    /// Bump seed
    pub bump: u8,
}

impl Pool {
    pub const SIZE: usize = 32 + 32 + 32 + 32 + 2 + 8 + 8 + 8 + 8 + 8 + 8 + 32 + 1 + 1;
}

/// LP token account (user's LP holdings)
#[account]
pub struct PoolLP {
    /// Total LP liquidity held by user
    pub liquidity: u64,
    /// Claimable fees in token A
    pub fee_a_claimable: u64,
    /// Claimable fees in token B
    pub fee_b_claimable: u64,
    /// Last claim timestamp
    pub last_claim_timestamp: i64,
    /// Bump seed
    pub bump: u8,
}

impl PoolLP {
    pub const SIZE: usize = 8 + 8 + 8 + 8 + 1;
}

/// Swap direction
#[derive(Clone, Copy, AnchorSerialize, AnchorDeserialize, PartialEq, Debug)]
pub enum SwapDirection {
    /// Token A to Token B
    AToB = 0,
    /// Token B to Token A
    BToA = 1,
}
