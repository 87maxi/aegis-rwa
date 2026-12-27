//! Token Manager - Events
//!
//! Event definitions for off-chain tracking

use anchor_lang::prelude::*;

/// Emitted when a new RWA mint is initialized
#[event]
pub struct MintInitialized {
    /// The mint account address
    pub mint: Pubkey,
    /// Number of decimals
    pub decimals: u8,
    /// Mint authority address
    pub mint_authority: Pubkey,
    /// Freeze authority address
    pub freeze_authority: Pubkey,
    /// Timestamp of initialization
    pub initialized_at: i64,
}

/// Emitted when tokens are minted
#[event]
pub struct MintTokensEvent {
    /// The mint account address
    pub mint: Pubkey,
    /// Destination account address
    pub destination: Pubkey,
    /// Mint authority who initiated the mint
    pub mint_authority: Pubkey,
    /// Amount of tokens minted
    pub amount: u64,
    /// Timestamp of minting
    pub minted_at: i64,
}

/// Emitted when tokens are burned
#[event]
pub struct BurnTokensEvent {
    /// The mint account address
    pub mint: Pubkey,
    /// Source account address
    pub source: Pubkey,
    /// Authority who initiated the burn
    pub authority: Pubkey,
    /// Amount of tokens burned
    pub amount: u64,
    /// Timestamp of burning
    pub burned_at: i64,
}

/// Emitted when a token account is frozen
#[event]
pub struct AccountFrozenEvent {
    /// The frozen token account address
    pub token_account: Pubkey,
    /// The mint account address
    pub mint: Pubkey,
    /// Freeze authority who initiated the freeze
    pub freeze_authority: Pubkey,
    /// Timestamp of freezing
    pub frozen_at: i64,
}

/// Emitted when a token account is unfrozen
#[event]
pub struct AccountUnfrozenEvent {
    /// The unfrozen token account address
    pub token_account: Pubkey,
    /// The mint account address
    pub mint: Pubkey,
    /// Freeze authority who initiated the thaw
    pub freeze_authority: Pubkey,
    /// Timestamp of thawing
    pub unfrozen_at: i64,
}
