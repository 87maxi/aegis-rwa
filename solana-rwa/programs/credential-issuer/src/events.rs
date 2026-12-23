// =============================================================================
// CREDENTIAL ISSUER PROGRAM - Events
// =============================================================================
//
// This module defines all events emitted by the credential issuer program.
//
// Rust Basics:
// ------------
//
// 1. #[event] (like Python logging):
//    - Defines event types that the program can emit
//    - Events are visible in transaction logs
//    - Used for monitoring and off-chain processing
//
// 2. Event structure:
//    - Struct-like definition
//    - All fields are public
//    - Automatically serialized for on-chain storage
//
// 3. Event emission:
//    - Use emit!(EventName { ... })
//    - Events are stored in transaction logs
//    - Can be indexed and queried by off-chain listeners
//
// Event Types:
// ------------
// - CredentialIssued: When a new credential is created
// - CredentialVerified: When a credential is successfully verified
// - CredentialRevoked: When a credential is revoked
// - CredentialSuspended: When a credential is suspended
// - CredentialRenewed: When a credential is renewed
// - ConfigUpdated: When program configuration changes

use anchor_lang::prelude::*;

/// Event emitted when a new credential is issued
#[event]
#[derive(Debug)]
pub struct CredentialIssued {
    /// Decentralized Identifier of the credential owner
    pub user_did: [u8; 64],

    /// SHA-256 hash of the credential
    pub credential_hash: [u8; 32],

    /// Type of credential issued
    pub credential_type: [u8; 16],

    /// Algorithm version used
    pub algorithm_version: [u8; 32],

    /// Timestamp when credential was issued (Unix timestamp)
    pub issued_at: i64,

    /// Timestamp when credential expires
    pub expires_at: i64,

    /// Authority who issued the credential
    pub issued_by: Pubkey,
}

/// Event emitted when a credential is successfully verified
#[event]
#[derive(Debug)]
pub struct CredentialVerified {
    /// Decentralized Identifier of the credential owner
    pub user_did: [u8; 64],

    /// SHA-256 hash of the credential that was verified
    pub credential_hash: [u8; 32],

    /// Type of credential that was verified
    pub credential_type: [u8; 16],

    /// Timestamp when verification occurred (Unix timestamp)
    pub verified_at: i64,

    /// Authority who performed verification
    pub verified_by: Pubkey,
}

/// Event emitted when a credential is revoked
#[event]
#[derive(Debug)]
pub struct CredentialRevoked {
    /// Decentralized Identifier of the credential owner
    pub user_did: [u8; 64],

    /// SHA-256 hash of the revoked credential
    pub credential_hash: [u8; 32],

    /// Reason for revocation (8 bytes max)
    pub reason: [u8; 8],

    /// Detailed reason notes (up to 32 bytes)
    pub notes: [u8; 32],

    /// Timestamp when revocation occurred (Unix timestamp)
    pub revoked_at: i64,

    /// Authority who revoked the credential
    pub revoked_by: Pubkey,

    /// Whether revocation can be reversed
    pub reversible: bool,
}

/// Event emitted when a credential is suspended
#[event]
#[derive(Debug)]
pub struct CredentialSuspended {
    /// Decentralized Identifier of the credential owner
    pub user_did: [u8; 64],

    /// SHA-256 hash of the suspended credential
    pub credential_hash: [u8; 32],

    /// Reason for suspension (8 bytes max)
    pub reason: [u8; 8],

    /// Detailed reason notes (up to 32 bytes)
    pub notes: [u8; 32],

    /// Timestamp when suspension occurred (Unix timestamp)
    pub suspended_at: i64,

    /// Timestamp when suspension expires (Unix timestamp)
    pub suspended_until: i64,

    /// Authority who suspended the credential
    pub suspended_by: Pubkey,
}

/// Event emitted when a credential is resumed/un-suspended
#[event]
#[derive(Debug)]
pub struct CredentialResumed {
    /// Decentralized Identifier of the credential owner
    pub user_did: [u8; 64],

    /// SHA-256 hash of the resumed credential
    pub credential_hash: [u8; 32],

    /// Timestamp when suspension was lifted (Unix timestamp)
    pub resumed_at: i64,

    /// Authority who lifted suspension
    pub resumed_by: Pubkey,
}

/// Event emitted when a credential is renewed
#[event]
#[derive(Debug)]
pub struct CredentialRenewed {
    /// Decentralized Identifier of the credential owner
    pub user_did: [u8; 64],

    /// SHA-256 hash of the renewed credential
    pub credential_hash: [u8; 32],

    /// New expiry timestamp (Unix timestamp)
    pub new_expiry_at: i64,

    /// Timestamp when renewal occurred (Unix timestamp)
    pub renewed_at: i64,

    /// Authority who renewed the credential
    pub renewed_by: Pubkey,
}

/// Event emitted when credential issuer configuration is updated
#[event]
#[derive(Debug)]
pub struct ConfigUpdated {
    /// Authority who updated the configuration
    pub updated_by: Pubkey,

    /// Timestamp when configuration was updated (Unix timestamp)
    pub updated_at: i64,

    /// New default expiry in seconds
    pub default_expiry_seconds: Option<u64>,

    /// Supported algorithms (as string representations)
    pub supported_algorithms: Vec<String>,
}

/// Event emitted when credential issuer state is initialized
#[event]
#[derive(Debug)]
pub struct IssuerInitialized {
    /// Authority who initialized the issuer
    pub initialized_by: Pubkey,

    /// Timestamp when initialization occurred (Unix timestamp)
    pub initialized_at: i64,

    /// Initial default expiry in seconds
    pub default_expiry_seconds: u64,

    /// Number of programs registered
    pub registered_programs: u64,
}

// =============================================================================
// MODULE EXPORTS
// =============================================================================

pub use events::*;
