// =============================================================================
// errors - Error definitions
// =============================================================================

use anchor_lang::prelude::*;

/// ErrorCode - Todos los errores posibles del compliance-hook
/// Error codes range from 6000-6099
#[error_code]
pub enum ErrorCode {
    /// 6000 - Unauthorized access
    #[msg("Unauthorized: Not the authority")]
    Unauthorized,

    /// 6001 - Transfer is paused
    #[msg("Transfer paused - try again later")]
    TransferPaused,

    /// 6002 - Identity not verified
    #[msg("Identity not verified")]
    IdentityNotVerified,

    /// 6003 - Receiver identity not verified
    #[msg("Receiver identity not verified")]
    ReceiverNotVerified,

    /// 6004 - Balance limit exceeded
    #[msg("Receiver balance limit exceeded")]
    BalanceLimitExceeded,

    /// 6005 - Vesting not complete
    #[msg("Vesting period not complete")]
    VestingLocked,

    /// 6006 - Stale price from oracle
    #[msg("Oracle price is stale")]
    StalePrice,

    /// 6007 - Low price confidence
    #[msg("Oracle price confidence too low")]
    LowPriceConfidence,

    /// 6008 - Insufficient reserves
    #[msg("Insufficient reserve backing")]
    InsufficientReserves,

    /// 6009 - Attestation expired
    #[msg("Reserve attestation expired")]
    ExpiredAttestation,

    /// 6010 - Sanctioned wallet
    #[msg("Wallet is on sanctions list")]
    SanctionedWallet,

    /// 6011 - Oracle unavailable
    #[msg("Oracle not responding")]
    OracleUnavailable,

    /// 6012 - Amount limit exceeded
    #[msg("Transfer amount exceeds limit")]
    AmountLimitExceeded,

    /// 6013 - Module already exists
    #[msg("Module already registered")]
    ModuleAlreadyExists,

    /// 6014 - Module not found
    #[msg("Module not registered")]
    ModuleNotFound,

    /// 6015 - Wrong program ID
    #[msg("Wrong program ID for oracle")]
    WrongProgramId,

    /// 6016 - KYC not verified
    #[msg("KYC verification failed")]
    KycNotVerified,

    /// 6017 - OFAC check failed
    #[msg("OFAC/sanctions check failed")]
    OfacCheckFailed,

    /// 6018 - Price validation failed
    #[msg("Price validation failed")]
    PriceValidationFailed,

    /// 6019 - Attestation validation failed
    #[msg("Attestation validation failed")]
    AttestationValidationFailed,

    /// 6020 - Metadata too long
    #[msg("Metadata exceeds maximum length")]
    MetadataTooLong,
}
