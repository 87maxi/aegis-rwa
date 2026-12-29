//! RWA AMM - Utility Functions

use anchor_lang::prelude::*;
use anchor_spl::token_2022::{Token2022, Mint, TokenAccount};

/// Calculate swap output using constant product formula (x * y = k)
pub fn calculate_swap_output(
    amount_in: u64,
    fee_bps: u16,
    _vault_in: &AccountInfo,
    _vault_out: &AccountInfo,
) -> Result<u64> {
    // In production, this would:
    // 1. Read vault balances
    // 2. Calculate output using x*y=k
    // 3. Apply fee
    // 4. Return output amount
    
    // For now, return a simplified calculation
    let fee_amount = (amount_in as u128 * fee_bps as u128) / 10000;
    let amount_in_after_fee = (amount_in as u128 - fee_amount) as u64;
    
    // Simplified output calculation (would use actual vault balances)
    let output_amount = amount_in_after_fee; // 1:1 for simplicity
    
    Ok(output_amount)
}

/// Calculate initial liquidity for first deposit
pub fn calculate_initial_liquidity(amount_a: u64, amount_b: u64) -> u64 {
    // Use geometric mean for initial liquidity
    ((amount_a as u128 * amount_b as u128) as f64).sqrt() as u64
}

/// Calculate LP token amounts for adding liquidity
pub fn calculate_liquidity_from_tokens(
    amount_a: u64,
    amount_b: u64,
    pool_liquidity: u64,
    pool_balance_a: u64,
    pool_balance_b: u64,
) -> u64 {
    if pool_liquidity == 0 {
        calculate_initial_liquidity(amount_a, amount_b)
    } else {
        let liquidity_a = (amount_a as u128 * pool_liquidity as u128) / (pool_balance_a as u128);
        let liquidity_b = (amount_b as u128 * pool_liquidity as u128) / (pool_balance_b as u128);
        liquidity_a.min(liquidity_b) as u64
    }
}

/// Calculate token amounts for removing liquidity
pub fn calculate_tokens_from_liquidity(
    liquidity: u64,
    pool_liquidity: u64,
    pool_balance_a: u64,
    pool_balance_b: u64,
) -> (u64, u64) {
    if pool_liquidity == 0 {
        (0, 0)
    } else {
        let amount_a = (liquidity as u128 * pool_balance_a as u128) / (pool_liquidity as u128);
        let amount_b = (liquidity as u128 * pool_balance_b as u128) / (pool_liquidity as u128);
        (amount_a as u64, amount_b as u64)
    }
}

/// Calculate pool price (token_a / token_b)
pub fn calculate_price(
    pool_balance_a: u64,
    pool_balance_b: u64,
) -> u128 {
    if pool_balance_b == 0 {
        return 0;
    }
    (pool_balance_a as u128 * 1_000_000_000) / (pool_balance_b as u128)
}

/// Calculate slippage
pub fn calculate_slippage(
    expected_amount: u64,
    actual_amount: u64,
) -> u16 {
    if expected_amount == 0 {
        return 0;
    }
    let difference = if expected_amount > actual_amount {
        expected_amount - actual_amount
    } else {
        0
    };
    ((difference as u128 * 10000) / (expected_amount as u128)) as u16
}

/// Verify token mint is valid
pub fn verify_token_mint(mint: &Account<Mint>) -> Result<()> {
    require!(!mint.is_initialized, ErrorCode::PoolNotInitialized);
    // Additional validation would go here
    Ok(())
}

/// Calculate fee amount
pub fn calculate_fee(amount: u64, fee_bps: u16) -> u64 {
    (amount as u128 * fee_bps as u128) / 10000
}

/// Get vault balance
pub fn get_vault_balance(vault: &AccountInfo) -> u64 {
    vault.lamports()
}
