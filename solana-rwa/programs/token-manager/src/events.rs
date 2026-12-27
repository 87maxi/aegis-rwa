//! Token Manager - Event Definitions
//!
//! Events emitted by the token-manager program for off-chain tracking

use anchor_lang::prelude::*;

/// Emitted when an RWA mint is initialized
#[event]
pub struct MintInitialized {
    /// The mint public key
    pub mint: Pubkey,
    /// Number of decimals
    pub decimals: u8,
    /// Mint authority public key
    pub mint_authority: Pubkey,
    /// Freeze authority public key
    pub freeze_authority: Pubkey,
    /// Unix timestamp of initialization
    pub initialized_at: i64,
}

/// Emitted when tokens are minted
#[event]
pub struct MintTokensEvent {
    /// The mint public key
    pub mint: Pubkey,
    /// Destination token account owner
    pub destination: Pubkey,
    /// Amount of tokens minted
    pub amount: u64,
    /// New total supply after mint
    pub supply: u64,
    /// Unix timestamp of mint
    pub minted_at: i64,
}

/// Emitted when tokens are burned
#[event]
pub struct BurnTokensEvent {
    /// The mint public key
    pub mint: Pubkey,
    /// Source token account owner
    pub source: Pubkey,
    /// Amount of tokens burned
    pub amount: u64,
    /// New total supply after burn
    pub supply: u64,
    /// Unix timestamp of burn
    pub burned_at: i64,
}

/// Emitted when a token account is frozen
#[event]
pub struct AccountFrozenEvent {
    /// The mint public key
    pub mint: Pubkey,
    /// Frozen token account public key
    pub account: Pubkey,
    /// Authority who performed the freeze
    pub frozen_by: Pubkey,
    /// Unix timestamp of freeze
    pub frozen_at: i64,
}

/// Emitted when a token account is unfrozen
#[event]
pub struct AccountUnfrozenEvent {
    /// The mint public key
    pub mint: Pubkey,
    /// Unfrozen token account public key
    pub account: Pubkey,
    /// Authority who performed the unfreeze
    pub unfrozen_by: Pubkey,
    /// Unix timestamp of unfreeze
    pub unfrozen_at: i64,
}
