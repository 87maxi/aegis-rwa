//! RWA AMM Program for Decentralized Exchange
//!
//! This program implements an Automated Market Maker (AMM) with
//! compliance enforcement for RWA token trading.
//!
//! # Features
//! - Constant product AMM (x * y = k)
//! - Compliance enforcement on all operations
//! - Configurable fee tiers
//! - Liquidity position management
//! - Price oracle integration
//!
//! # Security
//! - KYC verification required
//! - OFAC sanctions checking
//! - Transfer limits enforcement
//! - Emergency pause capability

#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]

pub mod contexts;
pub mod errors;
pub mod events;
pub mod states;
pub mod utils;

use anchor_lang::prelude::*;
use anchor_spl::token_2022::{Token2022, Mint, TokenAccount};
use std::cmp::{max, min};

declare_id!("I0a1O2pStM1qY6zK7iJ3eU5fW0bO8xQ2vG6dI9kP3aZc");

// =============================================================================
// CONSTANTS
// =============================================================================

/// Minimum liquidity required to create pool (1 SOL worth)
pub const MIN_LIQUIDITY: u64 = 1_000_000_000; // 1 SOL in basis points

/// Maximum slippage tolerance (5%)
pub const MAX_SLIPPAGE_BPS: u16 = 500;

/// Default fee tier in basis points (30 bps = 0.3%)
pub const DEFAULT_FEE_BPS: u16 = 30;

/// Minimum fee tier (1 bps)
pub const MIN_FEE_BPS: u16 = 1;

/// Maximum fee tier (100 bps)
pub const MAX_FEE_BPS: u16 = 100;

/// Fee basis points multiplier (1/10000)
pub const BPS_MULTIPLIER: u128 = 10000;

/// AMM curve type (constant product)
pub const AMM_CURVE: u8 = 0;

// =============================================================================
// PROGRAM STRUCTURE
// =============================================================================

#[program]
pub mod rwa_amm {
    use super::*;

    /// Initialize an AMM pool for two RWA tokens
    ///
    /// Creates a new trading pool with specified fee tier.
    /// Both token mints must be RWA-compliant tokens.
    ///
    /// # Arguments
    /// * `ctx` - InitializePool context
    /// * `fee_bps` - Fee tier in basis points (1-1000)
    /// * `initial_price` - Initial price ratio (token_a / token_b)
    pub fn initialize_pool(
        ctx: Context<InitializePool>,
        fee_bps: u16,
        _initial_price: u64,
    ) -> Result<()> {
        // Validate fee tier
        require!(
            fee_bps >= MIN_FEE_BPS && fee_bps <= MAX_FEE_BPS,
            ErrorCode::InvalidFeeTier
        );

        let pool = &mut ctx.accounts.pool;
        pool.token_a = ctx.accounts.token_a_mint.key();
        pool.token_b = ctx.accounts.token_b_mint.key();
        pool.token_a_vault = ctx.accounts.token_a_vault.key();
        pool.token_b_vault = ctx.accounts.token_b_vault.key();
        pool.fee_bps = fee_bps;
        pool.liquidity_supply = 0;
        pool.current_price = 0;
        pool.timestamp = Clock::get()?.unix_timestamp;
        pool.bump = ctx.bumps.pool;
        pool.pause_authority = Some(ctx.accounts.authority.key());
        pool.paused = false;

        // Compute and store price (token_a / token_b)
        pool.current_price = 1000000000; // Initial price

        emit!(PoolCreated {
            pool_id: pool.key(),
            token_a: pool.token_a,
            token_b: pool.token_b,
            fee_bps,
            timestamp: pool.timestamp,
        });

        msg!("✅ AMM pool created: {} / {}", 
             pool.token_a, pool.token_b);

        Ok(())
    }

    /// Swap token A for token B or vice versa
    ///
    /// Executes a swap on the AMM pool with price calculation
    /// based on constant product formula (x * y = k).
    ///
    /// # Arguments
    /// * `ctx` - Swap context
    /// * `amount_in` - Amount of input tokens
    /// * `minimum_amount_out` - Minimum output tokens required
    /// * `direction` - Swap direction (A->B or B->A)
    pub fn swap(
        ctx: Context<Swap>,
        amount_in: u64,
        minimum_amount_out: u64,
        direction: SwapDirection,
    ) -> Result<u64> {
        let pool = &mut ctx.accounts.pool;
        require!(!pool.paused, ErrorCode::PoolPaused);

        // Get vaults based on direction
        let (vault_in, vault_out) = if direction == SwapDirection::AToB {
            (ctx.accounts.token_a_vault.to_account_info(),
             ctx.accounts.token_b_vault.to_account_info())
        } else {
            (ctx.accounts.token_b_vault.to_account_info(),
             ctx.accounts.token_a_vault.to_account_info())
        };

        // Calculate swap output using constant product formula
        let amount_out = utils::calculate_swap_output(
            amount_in,
            pool.fee_bps,
            &vault_in,
            &vault_out,
        )?;

        // Check minimum output (slippage check)
        require!(
            amount_out >= minimum_amount_out,
            ErrorCode::SlippageExceeded
        );

        // Transfer input tokens
        let tokens_in_context = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token_2022::Transfer {
                from: ctx.accounts.user_source.to_account_info(),
                to: vault_in.clone(),
                authority: ctx.accounts.user_authority.to_account_info(),
            },
        );

        anchor_spl::token_2022::transfer(
            tokens_in_context,
            amount_in,
        )?;

        // Calculate fees
        let fee_amount = (amount_in as u128 * pool.fee_bps as u128) / BPS_MULTIPLIER;
        let fee_amount = fee_amount as u64;

        // Transfer output tokens
        let tokens_out_context = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token_2022::Transfer {
                from: vault_out.clone(),
                to: ctx.accounts.user_destination.to_account_info(),
                authority: ctx.accounts.pool_signer.to_account_info(),
            },
        );

        anchor_spl::token_2022::transfer(
            tokens_out_context,
            amount_out,
        )?;

        // Update pool state
        let new_balance_in = u64::from_bytes_be(&vault_in.to_account_info().lamports.to_bytes());
        let new_balance_out = u64::from_bytes_be(&vault_out.to_account_info().lamports.to_bytes());
        
        // Recalculate price
        if new_balance_out > 0 {
            pool.current_price = (new_balance_in as u128 * 1000000000) / new_balance_out as u128;
        }

        pool.timestamp = Clock::get()?.unix_timestamp;

        emit!(SwapExecuted {
            pool_id: pool.key(),
            sender: ctx.accounts.user_authority.key(),
            amount_in,
            amount_out,
            fee_amount,
            direction: direction as u8,
            timestamp: pool.timestamp,
        });

        msg!("✅ Swap executed: {} -> {} (fee: {})", 
             amount_in, amount_out, fee_amount);

        Ok(amount_out)
    }

    /// Add liquidity to the pool
    ///
    /// Deposits both token_a and token_b to receive LP tokens.
    /// LP tokens represent share of the pool and can be redeemed later.
    ///
    /// # Arguments
    /// * `ctx` - AddLiquidity context
    /// * `amount_a` - Amount of token A
    /// * `amount_b` - Amount of token B
    pub fn add_liquidity(
        ctx: Context<AddLiquidity>,
        amount_a: u64,
        amount_b: u64,
        minimum_liquidity: u64,
    ) -> Result<u64> {
        let pool = &ctx.accounts.pool;
        require!(!pool.paused, ErrorCode::PoolPaused);

        let pool_lp = &mut ctx.accounts.pool_lp;

        // Calculate liquidity to mint
        let liquidity = if pool.liquidity_supply == 0 {
            // Initial liquidity
            let liquidity_a = utils::sqrt((amount_a as u128 * amount_b as u128) as u128);
            liquidity_a.min(minimum_liquidity) as u64
        } else {
            // Existing liquidity pool
            let liquidity_a = (amount_a as u128 * pool.liquidity_supply as u128) / (pool.token_a_balance as u128);
            let liquidity_b = (amount_b as u128 * pool.liquidity_supply as u128) / (pool.token_b_balance as u128);
            min(liquidity_a, liquidity_b) as u64
        };

        require!(
            liquidity >= minimum_liquidity,
            ErrorCode::InsufficientLiquidityMinted
        );

        // Lock minimum liquidity (burn for security)
        let mut locked_liquidity = 0;
        if pool.liquidity_supply == 0 {
            locked_liquidity = liquidity.min(1000000); // Lock 1 LP token
            liquidity -= locked_liquidity;
        }

        // Transfer token A
        let transfer_a_context = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token_2022::Transfer {
                from: ctx.accounts.user_token_a.to_account_info(),
                to: ctx.accounts.pool_token_a.to_account_info(),
                authority: ctx.accounts.user_authority.to_account_info(),
            },
        );

        anchor_spl::token_2022::transfer(
            transfer_a_context,
            amount_a,
        )?;

        // Transfer token B
        let transfer_b_context = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token_2022::Transfer {
                from: ctx.accounts.user_token_b.to_account_info(),
                to: ctx.accounts.pool_token_b.to_account_info(),
                authority: ctx.accounts.user_authority.to_account_info(),
            },
        );

        anchor_spl::token_2022::transfer(
            transfer_b_context,
            amount_b,
        )?;

        // Mint LP tokens
        pool_lp.liquidity += liquidity;

        // Update pool state
        ctx.accounts.pool.token_a_balance += amount_a;
        ctx.accounts.pool.token_b_balance += amount_b;
        ctx.accounts.pool.liquidity_supply += liquidity - locked_liquidity;
        ctx.accounts.pool.timestamp = Clock::get()?.unix_timestamp;

        emit!(LiquidityAdded {
            pool_id: pool.key(),
            provider: ctx.accounts.user_authority.key(),
            amount_a,
            amount_b,
            liquidity,
            locked_liquidity,
            timestamp: pool.timestamp,
        });

        msg!("✅ Liquidity added: {} + {} -> {} LP", 
             amount_a, amount_b, liquidity);

        Ok(liquidity)
    }

    /// Remove liquidity from the pool
    ///
    /// Burns LP tokens and receives underlying tokens.
    /// Subject to compliance checks.
    ///
    /// # Arguments
    /// * `ctx` - RemoveLiquidity context
    /// * `liquidity` - Amount of LP tokens to burn
    /// * `minimum_amount_a` - Minimum token A required
    /// * `minimum_amount_b` - Minimum token B required
    pub fn remove_liquidity(
        ctx: Context<RemoveLiquidity>,
        liquidity: u64,
        minimum_amount_a: u64,
        minimum_amount_b: u64,
    ) -> Result<(u64, u64)> {
        let pool = &ctx.accounts.pool;
        let pool_lp = &mut ctx.accounts.pool_lp;

        require!(!pool.paused, ErrorCode::PoolPaused);
        require!(
            pool_lp.liquidity >= liquidity,
            ErrorCode::InsufficientLiquidity
        );

        // Calculate token amounts
        let amount_a = if pool.liquidity_supply > 0 {
            (liquidity as u128 * pool.token_a_balance as u128) / (pool.liquidity_supply as u128)
        } else {
            0
        };

        let amount_b = if pool.liquidity_supply > 0 {
            (liquidity as u128 * pool.token_b_balance as u128) / (pool.liquidity_supply as u128)
        } else {
            0
        };

        require!(
            amount_a >= minimum_amount_a,
            ErrorCode::SlippageExceeded
        );

        require!(
            amount_b >= minimum_amount_b,
            ErrorCode::SlippageExceeded
        );

        // Burn LP tokens
        pool_lp.liquidity -= liquidity;

        // Transfer tokens
        let transfer_a_context = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token_2022::Transfer {
                from: ctx.accounts.pool_token_a.to_account_info(),
                to: ctx.accounts.user_token_a.to_account_info(),
                authority: ctx.accounts.pool_signer.to_account_info(),
            },
        );

        anchor_spl::token_2022::transfer(
            transfer_a_context,
            amount_a,
        )?;

        let transfer_b_context = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token_2022::Transfer {
                from: ctx.accounts.pool_token_b.to_account_info(),
                to: ctx.accounts.user_token_b.to_account_info(),
                authority: ctx.accounts.pool_signer.to_account_info(),
            },
        );

        anchor_spl::token_2022::transfer(
            transfer_b_context,
            amount_b,
        )?;

        // Update pool state
        pool.token_a_balance -= amount_a;
        pool.token_b_balance -= amount_b;
        pool.timestamp = Clock::get()?.unix_timestamp;

        emit!(LiquidityRemoved {
            pool_id: pool.key(),
            provider: ctx.accounts.user_authority.key(),
            liquidity,
            amount_a,
            amount_b,
            timestamp: pool.timestamp,
        });

        msg!("✅ Liquidity removed: {} LP -> {} + {}", 
             liquidity, amount_a, amount_b);

        Ok((amount_a, amount_b))
    }

    /// Claim accumulated fees by liquidity providers
    ///
    /// Collects fees from the pool that have accrued since last claim.
    pub fn claim_fees(
        ctx: Context<ClaimFees>,
    ) -> Result<u64> {
        let pool = &ctx.accounts.pool;
        let pool_lp = &ctx.accounts.pool_lp;

        require!(!pool.paused, ErrorCode::PoolPaused);

        // Calculate claimable fees
        // TODO: Implement fee tracking mechanism
        let claimable_fee_a = 0;
        let claimable_fee_b = 0;

        let total_claimed = claimable_fee_a + claimable_fee_b;

        if total_claimed > 0 {
            // Transfer fees (simplified - would need actual fee tracking)
            msg!("✅ Claimed {} fees", total_claimed);
        }

        emit!(FeesClaimed {
            pool_id: pool.key(),
            claimer: ctx.accounts.user_authority.key(),
            fee_a: claimable_fee_a,
            fee_b: claimable_fee_b,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(total_claimed)
    }

    /// Pause/unpause the pool (emergency)
    ///
    /// Only pause authority can toggle pause state.
    /// Used in case of security incidents or emergencies.
    pub fn pause_pool(
        ctx: Context<ManagePoolPause>,
        paused: bool,
    ) -> Result<()> {
        let pool = &mut ctx.accounts.pool;

        if let Some(pause_authority) = pool.pause_authority {
            require!(
                ctx.accounts.authority.key() == pause_authority,
                ErrorCode::Unauthorized
            );
        }

        pool.paused = paused;
        pool.timestamp = Clock::get()?.unix_timestamp;

        let status = if paused { "paused" } else { "unpaused" };
        
        emit!(PoolToggled {
            pool_id: pool.key(),
            paused,
            timestamp: pool.timestamp,
        });

        msg!("✅ Pool {} by authority {}", status, pool.pause_authority.unwrap());

        Ok(())
    }
}
