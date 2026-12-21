// =============================================================================
// pyth-mock - Mock Pyth Price Feed for Localnet Testing
// =============================================================================
//
// Este programa simula un Pyth Price Feed para testing en localnet/devnet
// Proporciona API compatible con Pyth SDK para desarrollo local
//
// Features:
// - Crear price feeds mock
// - Actualizar precios manualmente
// - Configurar confidence intervals
// - Simular scenarios (stale, volatile)
//
// Rust Basics for Python/Go/PHP/Perl Developers:
// -----------------------------------------------
// Este programa es una SIMULACIÓN de Pyth Network para testing
// Similar a usar Django's test client o Flask's test client
//
// 1. PRICE FEED:
//    - Como un "modelo" en Django ORM
//    - Almacena datos en-chain con timestamps
//
// 2. UPDATE PRICE:
//    - Como un "PUT request" en REST API
//    - Actualiza estado actual con nuevo precio
//
// 3. VALIDATION:
//    - Check freshness (timestamp recent)
//    - Check confidence (error margin)
//    - Similar a validaciones en Pydantic models

#![allow(clippy::arithmetic_side_effects)]

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;

declare_id!("PyThMoCk11111111111111111111111111111");

#[program]
pub mod pyth_mock {
    use super::*;

    /// Initialize a new price feed
    ///
    /// Usage:
    ///   pythMock.initialize(feedId, initialPrice, confidence)
    ///
    /// Args:
    ///   feedId: Unique identifier for the price feed
    ///   initialPrice: Initial price value
    ///   confidence: Initial confidence interval
    
    pub fn initialize_feed(
        ctx: Context<InitializeFeed>,
        feed_id: Pubkey,
        price: i64,
        confidence: u64,
        expo: i32,
    ) -> Result<()> {
        let feed = &mut ctx.accounts.feed;
        
        feed.feed_id = feed_id;
        feed.price = price;
        feed.confidence = confidence;
        feed.expo = expo;
        feed.publish_time = Clock::get()?.unix_timestamp;
        feed.authority = ctx.accounts.authority.key();
        feed.bump = ctx.bumps.feed;
        
        emit!(FeedInitialized {
            feed_id: feed.feed_id,
            price: feed.price,
            confidence: feed.confidence,
            timestamp: feed.publish_time
        });
        
        Ok(())
    }

    /// Update an existing price feed
    ///
    /// Usage:
    ///   pythMock.update_price(feedId, newPrice, newConfidence)
    ///
    /// Args:
    ///   feedId: ID del feed existente
    ///   newPrice: Nuevo precio
    ///   newConfidence: Nuevo confidence interval
    
    pub fn update_price(
        ctx: Context<UpdatePrice>,
        feed_id: Pubkey,
        price: i64,
        confidence: u64,
    ) -> Result<()> {
        let feed = &mut ctx.accounts.feed;
        require!(feed.feed_id == feed_id, ErrorCode::FeedNotFound);
        require!(feed.authority == ctx.accounts.authority.key(), ErrorCode::Unauthorized);
        
        feed.price = price;
        feed.confidence = confidence;
        feed.publish_time = Clock::get()?.unix_timestamp;
        
        emit!(PriceUpdated {
            feed_id: feed.feed_id,
            price: feed.price,
            confidence: feed.confidence,
            timestamp: feed.publish_time
        });
        
        Ok(())
    }

    /// Get the current price (view function)
    ///
    /// Returns: PriceInfo with current price and metadata
    
    pub fn get_price(_ctx: Context<GetPrice>, feed_id: Pubkey) -> Result<PriceInfo> {
        let feed = ctx.accounts.feed;
        require!(feed.feed_id == feed_id, ErrorCode::FeedNotFound);
        
        let now = Clock::get()?.unix_timestamp;
        let staleness = now - feed.publish_time;
        
        Ok(PriceInfo {
            price: feed.price,
            confidence: feed.confidence,
            expo: feed.expo,
            publish_time: feed.publish_time,
            staleness,
            is_stale: staleness > 60, // 60 segundos threshold
        })
    }
}

// =============================================================================
// ACCOUNTS
// =============================================================================

#[derive(Accounts)]
pub struct InitializeFeed<'info> {
    #[account(
        init,
        seeds = [b"feed", feed_id.as_ref()],
        bump,
        payer = payer,
        space = 8 + 32 + 8 + 8 + 4 + 8 + 32 + 1
    )]
    pub feed: Account<'info, PriceFeed>,
    
    pub feed_id: AccountInfo<'info>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub authority: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePrice<'info> {
    #[account(
        mut,
        seeds = [b"feed", feed.feed_id.as_ref()],
        bump
    )]
    pub feed: Account<'info, PriceFeed>,
    
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct GetPrice<'info> {
    #[account(
        seeds = [b"feed", feed_id.as_ref()],
        bump
    )]
    pub feed: Account<'info, PriceFeed>,
    
    pub feed_id: AccountInfo<'info>,
}

// =============================================================================
// STATES
// =============================================================================

/// PriceFeed - Simulación de un Pyth Price Feed
#[account]
pub struct PriceFeed {
    /// Unique identifier
    pub feed_id: Pubkey,
    
    /// Price value (with expo for decimals)
    pub price: i64,
    
    /// Confidence interval (95% confidence)
    pub confidence: u64,
    
    /// Exponent for price (10^expo)
    pub expo: i32,
    
    /// Timestamp of last update
    pub publish_time: i64,
    
    /// Authority who can update
    pub authority: Pubkey,
    
    /// Bump seed
    pub bump: u8,
}

/// PriceInfo - Information returned from get_price
#[derive(Clone, Debug, Pod, SolPack)]
pub struct PriceInfo {
    pub price: i64,
    pub confidence: u64,
    pub expo: i32,
    pub publish_time: i64,
    pub staleness: i64,
    pub is_stale: bool,
}

// =============================================================================
// EVENTS
// =============================================================================

#[event]
pub struct FeedInitialized {
    pub feed_id: Pubkey,
    pub price: i64,
    pub confidence: u64,
    pub timestamp: i64,
}

#[event]
pub struct PriceUpdated {
    pub feed_id: Pubkey,
    pub price: i64,
    pub confidence: u64,
    pub timestamp: i64,
}

// =============================================================================
// ERRORS
// =============================================================================

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Feed not found")]
    FeedNotFound,
    
    #[msg("Unauthorized")]
    Unauthorized,
}
