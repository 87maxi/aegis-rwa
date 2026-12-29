//! Compliance Hook Refactor - Error Definitions
//!
//! Updated error codes with clear descriptions for security issues.

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    /// 6000 - Unauthorized access
    #[msg("Unauthorized: Not the authority")]
    Unauthorized,

    /// 6001 - Transfer is paused
    #[msg("Transfer paused - try again later")]
    TransferPaused,

    /// 6002 - Identity not verified (Merkle proof required)
    #[msg("Identity not verified: Merkle proof required")]
    IdentityNotVerified,

    /// 6003 - Receiver identity not verified
    #[msg("Receiver identity not verified")]
    ReceiverNotVerified,

    /// 6004 - Metadata too long
    #[msg("Metadata exceeds maximum length (64 chars)")]
    MetadataTooLong,

    /// 6005 - Sanctioned wallet
    #[msg("Wallet is on sanctions list")]
    SanctionedWallet,

    /// 6006 - Invalid identity program
    #[msg("Identity account not owned by identity-verifier program")]
    InvalidIdentityProgram,

    /// 6007 - Invalid oracle program
    #[msg("Oracle account not owned by compliance-oracle program")]
    InvalidOracleProgram,

    /// 6008 - Oracle unavailable
    #[msg("Oracle not responding")]
    OracleUnavailable,

    /// 6009 - Stale oracle data
    #[msg("Oracle data is stale")]
    StaleOracleData,

    /// 6010 - Insufficient reserves
    #[msg("Insufficient reserve backing")]
    InsufficientReserves,

    /// 6011 - Attestation expired
    #[msg("Reserve attestation expired")]
    ExpiredAttestation,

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

    // ==========================================================================
    // NEW ERROR CODES FOR TRANSFER HOOK VALIDATION (6020-6029)
    // ==========================================================================

    /// 6020 - Identity invalid (Merkle proof failed)
    #[msg("Identity invalid: Merkle proof verification failed")]
    IdentityInvalid,

    /// 6021 - Recipient on sanctions list
    #[msg("Recipient on sanctions list")]
    SanctionedRecipient,

    /// 6022 - Recipient frozen
    #[msg("Recipient account is frozen")]
    RecipientFrozen,

    /// 6023 - Invalid mint owner
    #[msg("Invalid mint account ownership")]
    InvalidMintOwner,

    /// 6024 - Invalid token program
    #[msg("Invalid token program owner")]
    InvalidTokenProgram,

    /// 6025 - Invalid source owner
    #[msg("Invalid source token account owner")]
    InvalidOwner,
}
