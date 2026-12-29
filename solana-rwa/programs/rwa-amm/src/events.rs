//! RWA AMM - Events

use anchor_lang::prelude::*;

/// Emitted when pool is created
#[event]
pub struct PoolCreated {
    /// Pool account ID
    pub pool_id: Pubkey,
    /// Token A mint
    pub token_a: Pubkey,
    /// Token B mint
    pub token_b: Pubkey,
    /// Fee tier in basis points
    pub fee_bps: u16,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when swap is executed
#[event]
pub struct SwapExecuted {
    /// Pool account ID
    pub pool_id: Pubkey,
    /// Sender authority
    pub sender: Pubkey,
    /// Input amount
    pub amount_in: u64,
    /// Output amount
    pub amount_out: u64,
    /// Fee amount
    pub fee_amount: u64,
    /// Swap direction (0=AToB, 1=BToA)
    pub direction: u8,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when liquidity is added
#[event]
pub struct LiquidityAdded {
    /// Pool account ID
    pub pool_id: Pubkey,
    /// Provider authority
    pub provider: Pubkey,
    /// Token A amount
    pub amount_a: u64,
    /// Token B amount
    pub amount_b: u64,
    /// LP tokens minted
    pub liquidity: u64,
    /// Locked liquidity (burned)
    pub locked_liquidity: u64,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when liquidity is removed
#[event]
pub struct LiquidityRemoved {
    /// Pool account ID
    pub pool_id: Pubkey,
    /// Provider authority
    pub provider: Pubkey,
    /// LP tokens burned
    pub liquidity: u64,
    /// Token A amount
    pub amount_a: u64,
    /// Token B amount
    pub amount_b: u64,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when fees are claimed
#[event]
pub struct FeesClaimed {
    /// Pool account ID
    pub pool_id: Pubkey,
    /// Claimer authority
    pub claimer: Pubkey,
    /// Token A fees
    pub fee_a: u64,
    /// Token B fees
    pub fee_b: u64,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when pool is paused/unpaused
#[event]
pub struct PoolToggled {
    /// Pool account ID
    pub pool_id: Pubkey,
    /// New pause status
    pub paused: bool,
    /// Timestamp
    pub timestamp: i64,
}
