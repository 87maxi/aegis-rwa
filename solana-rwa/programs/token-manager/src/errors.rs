//! Token Manager - Error Definitions
//!
//! Error codes for the token-manager program.
//! Error codes range from 6100-6199

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    /// 6100 - Invalid amount
    #[msg("Invalid amount: must be greater than 0")]
    InvalidAmount,

    /// 6101 - Supply cap exceeded
    #[msg("Supply cap exceeded: cannot mint more than maximum supply")]
    SupplyCapExceeded,

    /// 6102 - Unauthorized mint
    #[msg("Unauthorized: only mint authority can mint")]
    UnauthorizedMint,

    /// 6103 - Unauthorized burn
    #[msg("Unauthorized: only token owner can burn")]
    UnauthorizedBurn,

    /// 6104 - Unauthorized freeze
    #[msg("Unauthorized: only freeze authority can freeze")]
    UnauthorizedFreeze,

    /// 6105 - Account not frozen
    #[msg("Account already frozen")]
    AccountNotFrozen,

    /// 6106 - Account not thawed
    #[msg("Account already thawed")]
    AccountNotThawed,

    /// 6107 - Invalid mint authority
    #[msg("Invalid mint authority provided")]
    InvalidMintAuthority,

    /// 6108 - Invalid freeze authority
    #[msg("Invalid freeze authority provided")]
    InvalidFreezeAuthority,

    /// 6109 - Token account not associated with mint
    #[msg("Token account not associated with this mint")]
    TokenAccountNotAssociated,

    /// 6110 - Insufficient balance
    #[msg("Insufficient balance in token account")]
    InsufficientBalance,
}
