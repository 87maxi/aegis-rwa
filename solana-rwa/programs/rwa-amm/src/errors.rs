//! RWA AMM - Error Codes

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    /// 8000 - Unauthorized access
    #[msg("Unauthorized: Not the authority")]
    Unauthorized,

    /// 8001 - Pool is paused
    #[msg("Pool is paused")]
    PoolPaused,

    /// 8002 - Invalid fee tier
    #[msg("Invalid fee tier: must be between 1-1000 bps")]
    InvalidFeeTier,

    /// 8003 - Slippage exceeded
    #[msg("Slippage exceeded minimum amount")]
    SlippageExceeded,

    /// 8004 - Insufficient liquidity
    #[msg("Insufficient liquidity available")]
    InsufficientLiquidity,

    /// 8005 - Insufficient liquidity minted
    #[msg("Insufficient liquidity minted")]
    InsufficientLiquidityMinted,

    /// 8006 - Pool not initialized
    #[msg("Pool not initialized")]
    PoolNotInitialized,

    /// 8007 - Insufficient balance
    #[msg("Insufficient token balance")]
    InsufficientBalance,

    /// 8008 - Invalid token mint
    #[msg("Invalid token mint address")]
    InvalidTokenMint,

    /// 8009 - Duplicate pool
    #[msg("Pool already exists for this token pair")]
    DuplicatePool,

    /// 8010 - Invalid swap direction
    #[msg("Invalid swap direction")]
    InvalidSwapDirection,

    /// 8011 - Invalid price calculation
    #[msg("Invalid price calculation")]
    InvalidPriceCalculation,

    /// 8012 - Zero amount not allowed
    #[msg("Zero amount not allowed")]
    ZeroAmount,

    /// 8013 - LP tokens insufficient
    #[msg("Insufficient LP tokens")]
    LPInsufficient,
}
