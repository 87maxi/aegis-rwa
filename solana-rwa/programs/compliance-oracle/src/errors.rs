// =============================================================================
// COMPLIANCE ORACLE - Errors
// =============================================================================

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("List full")]
    ListFull,

    #[msg("Max sanctioned exceeded")]
    MaxSanctionedExceeded,
}
