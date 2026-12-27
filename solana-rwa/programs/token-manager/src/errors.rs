//! Token Manager - Error Definitions
//!
//! Error codes for the token-manager program.
//! Error codes range from 6100-6199

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    /// 6100 - Invalid token amount
    #[msg("Invalid token amount: must be greater than 0")]
    InvalidAmount,

    /// 6101 - Supply exceeds maximum
    #[msg("Token supply exceeds maximum allowed")]
    SupplyExceeded,

    /// 6102 - Insufficient balance
    #[msg("Insufficient token balance")]
    InsufficientBalance,

    /// 6103 - Account not frozen
    #[msg("Token account is not frozen")]
    AccountNotFrozen,

    /// 6104 - Account already frozen
    #[msg("Token account is already frozen")]
    AccountAlreadyFrozen,

    /// 6105 - Not freeze authority
    #[msg("Caller is not the freeze authority")]
    NotFreezeAuthority,

    /// 6106 - Invalid mint authority
    #[msg("Caller is not the mint authority")]
    InvalidMintAuthority,

    /// 6107 - Token account owner mismatch
    #[msg("Token account owner does not match expected")]
    TokenAccountOwnerMismatch,

    /// 6108 - Invalid mint account
    #[msg("Invalid mint account configuration")]
    InvalidMintAccount,

    /// 6109 - Account already initialized
    #[msg("Account is already initialized")]
    AccountAlreadyInitialized,

    /// 6110 - Invalid token program
    #[msg("Invalid token program specified")]
    InvalidTokenProgram,
}
