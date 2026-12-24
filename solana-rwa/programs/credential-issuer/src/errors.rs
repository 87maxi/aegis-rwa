// =============================================================================
// CREDENTIAL ISSUER PROGRAM - Error Codes
// =============================================================================
//
// This module defines all possible error codes for the credential issuer program.
//
// Rust Basics:
// ------------
//
// 1. #[error_code] (like Python @dataclass for errors):
//    - Defines error codes for the program
//    - Each variant gets a unique error code (0-999)
//    - Used with require! macro for validation
//
// 2. ErrorCode enum:
//    - List of all possible errors
//    - Each error has a message for debugging
//    - Can be matched and handled in frontend
//
// 3. Error code numbering:
//    - 0-99: Generic errors
//    - 100-199: Credential-related errors
//    - 200-299: Authorization errors
//    - 300-399: State validation errors
//    - 400-499: Business logic errors
//
// Usage:
// ------
// require!(condition, ErrorCode::SomeError);
// This will:
// 1. Check condition is true
// 2. If false, return error with code and message
// 3. Frontend can catch and display user-friendly message

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    // =========================================================================
    // Generic Errors (0-99)
    // =========================================================================

    #[msg("Unauthorized - caller is not authorized")]
    Unauthorized = 100,

    #[msg("Invalid instruction - unknown instruction called")]
    InvalidInstruction = 101,

    #[msg("Program ID mismatch - wrong program called")]
    ProgramIdMismatch = 102,

    // =========================================================================
    // Credential Errors (100-199)
    // =========================================================================

    #[msg("Credential ID does not match")]
    InvalidCredential = 200,

    #[msg("Credential type is invalid - must be KYC, AML, or Both")]
    InvalidCredentialType = 202,

    #[msg("Credential type does not match - expected different type")]
    CredentialTypeMismatch = 203,

    #[msg("Credential is not active - must be active to proceed")]
    CredentialNotActive = 204,

    #[msg("Credential has expired - expiry timestamp passed")]
    CredentialExpired = 205,

    #[msg("Credential is revoked - cannot be used")]
    CredentialRevoked = 206,

    #[msg("Credential not found - no credential exists for this DID")]
    CredentialNotFound = 207,

    #[msg("Credential already exists - credential for this DID already issued")]
    CredentialAlreadyExists = 208,

    #[msg("Credential hash mismatch - provided hash does not match stored hash")]
    CredentialHashMismatch = 209,

    #[msg("Invalid credential ID - credential ID format is invalid")]
    InvalidCredentialId = 210,

    // =========================================================================
    // Algorithm/Version Errors (200-249)
    // =========================================================================

    #[msg("Unsupported algorithm version - algorithm not supported")]
    UnsupportedAlgorithmVersion = 300,

    #[msg("Algorithm version mismatch - expected different version")]
    AlgorithmVersionMismatch = 301,

    // =========================================================================
    // Status Errors (250-299)
    // =========================================================================

    #[msg("Invalid status - status value is invalid")]
    InvalidStatus = 350,

    #[msg("Cannot change status from current state - invalid status transition")]
    InvalidStatusTransition = 351,

    // =========================================================================
    // Metadata Errors (300-349)
    // =========================================================================

    #[msg("Metadata too long - exceeds maximum length")]
    MetadataTooLong = 400,

    #[msg("Invalid metadata format - metadata format is invalid")]
    InvalidMetadata = 401,

    // =========================================================================
    // Validation Errors (350-399)
    // =========================================================================

    #[msg("Invalid user DID - DID format is invalid")]
    InvalidUserDID = 450,

    #[msg("Invalid credential hash - hash format is invalid")]
    InvalidCredentialHash = 451,

    #[msg("Invalid timestamp - timestamp is in the future")]
    InvalidTimestamp = 452,

    // =========================================================================
    // State Errors (400-449)
    // =========================================================================

    #[msg("Credential issuer state not initialized")]
    StateNotInitialized = 500,

    #[msg("Invalid state - state is in invalid state")]
    InvalidState = 501,

    // =========================================================================
    // Business Logic Errors (450-499)
    // =========================================================================

    #[msg("Cannot issue credential - prerequisites not met")]
    CannotIssueCredential = 550,

    #[msg("Cannot verify credential - verification failed")]
    CannotVerifyCredential = 551,

    #[msg("Cannot revoke credential - revocation prerequisites not met")]
    CannotRevokeCredential = 552,

    #[msg("Cannot suspend credential - suspension prerequisites not met")]
    CannotSuspendCredential = 553,

    // =========================================================================
    // CPI Errors (500-549)
    // =========================================================================

    #[msg("CPI failed - cross-program invocation failed")]
    CpIFailed = 600,

    #[msg("CPI account mismatch - CPI account parameters incorrect")]
    CpIAccountMismatch = 601,

    // =========================================================================
    // System Errors (550-599)
    // =========================================================================

    #[msg("Insufficient funds - not enough SOL to pay for rent")]
    InsufficientFunds = 650,

    #[msg("Account not writable - account is not writable")]
    AccountNotWritable = 651,

    #[msg("Account already initialized - account was already initialized")]
    AccountAlreadyInitialized = 652,

    #[msg("Account not initialized - account needs to be initialized first")]
    AccountNotInitialized = 653,
}
