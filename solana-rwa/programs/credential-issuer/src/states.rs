// =============================================================================
// CREDENTIAL ISSUER PROGRAM - States
// =============================================================================
//
// This module defines the on-chain data structures for credential management.
//
// CredentialAccount (PDA): [b"credential", user_did]
//   - Stores individual credential records with hash, type, status, expiry
//
// Rust Basics for Python/Go/PHP/Perl Developers:
// -----------------------------------------------
//
// 1. STRUCT (like Python dataclass):
//    - Groups related data together
//    - Can derive traits for serialization/deserialization
//    - Use #[account] for on-chain storage
//
// 2. ENUM (like Python Enum):
//    - Defines variants (states, types)
//    - Can have associated data
//    - Used for status, type, error codes
//
// 3. CONSTANTS:
//    - pub const = module-level constant
//    - Immutable, defined once, used everywhere
//    - Analogous to Python's UPPER_CASE constants
//
// 4. IMPLEMENTATION BLOCK:
//    - Like Python class methods
//    - impl StructName { ... }
//    - Can have associated functions (static methods)
//
// 5. TRAIT IMPLEMENTATION:
//    - Define behavior (e.g., BorshSerialize, BorshDeserialize)
//    - Similar to Python abc.ABC or interfaces

use anchor_lang::prelude::*;

// =============================================================================
// CONSTANTS - Global configuration values
// =============================================================================

/// Maximum length of credential type string (null-terminated)
pub const MAX_CREDENTIAL_TYPE_LEN: usize = 16;

/// Maximum length of algorithm version string (null-terminated)
pub const MAX_ALGORITHM_VERSION_LEN: usize = 32;

/// Maximum length of metadata string (null-terminated)
pub const MAX_METADATA_LEN: usize = 128;

/// Default expiry in seconds (1 year)
pub const DEFAULT_EXPIRY_SECONDS: u64 = 365 * 24 * 3600;

/// Default expiry for AML credentials (2 years)
pub const AML_DEFAULT_EXPIRY_SECONDS: u64 = 2 * 365 * 24 * 3600;

/// Maximum number of credential statuses
pub const MAX_CREDENTIAL_STATUS_LEN: usize = 16;

// =============================================================================
// ENUMS - Credential types and status
// =============================================================================

/// Type of credential being issued
#[derive(Clone, Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum CredentialType {
    /// KYC (Know Your Customer) credential
    Kyc,
    /// AML (Anti-Money Laundering) credential
    Aml,
    /// Both KYC and AML combined
    Both,
    /// Reserved for future use
    Custom(u8),
}

impl CredentialType {
    /// Convert from bytes array
    pub fn from_bytes(bytes: &[u8; MAX_CREDENTIAL_TYPE_LEN]) -> Option<Self> {
        match bytes {
            b if b == Self::KYC_BYTES => Some(Self::Kyc),
            b if b == Self::AML_BYTES => Some(Self::Aml),
            b if b == Self::BOTH_BYTES => Some(Self::Both),
            _ => None,
        }
    }

    /// Convert to bytes array
    pub fn to_bytes(&self) -> [u8; MAX_CREDENTIAL_TYPE_LEN] {
        match self {
            Self::Kyc => Self::KYC_BYTES,
            Self::Aml => Self::AML_BYTES,
            Self::Both => Self::BOTH_BYTES,
            Self::Custom(_) => [0u8; MAX_CREDENTIAL_TYPE_LEN],
        }
    }

    /// Get string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Kyc => "kyc",
            Self::Aml => "aml",
            Self::Both => "both",
            Self::Custom(_) => "custom",
        }
    }
}

/// Status of a credential
#[derive(Clone, Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum CredentialStatus {
    /// Credential is active and valid
    Active,
    /// Credential is temporarily suspended
    Suspended,
    /// Credential has been revoked
    Revoked,
}

impl CredentialStatus {
    /// Convert from bytes array
    pub fn from_bytes(bytes: &[u8; MAX_CREDENTIAL_STATUS_LEN]) -> Option<Self> {
        match bytes {
            b if b == Self::ACTIVE_BYTES => Some(Self::Active),
            b if b == Self::SUSPENDED_BYTES => Some(Self::Suspended),
            b if b == Self::REVOKED_BYTES => Some(Self::Revoked),
            _ => None,
        }
    }

    /// Convert to bytes array
    pub fn to_bytes(&self) -> [u8; MAX_CREDENTIAL_STATUS_LEN] {
        match self {
            Self::Active => Self::ACTIVE_BYTES,
            Self::Suspended => Self::SUSPENDED_BYTES,
            Self::Revoked => Self::REVOKED_BYTES,
        }
    }

    /// Get string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Revoked => "revoked",
        }
    }

    /// Check if status allows transfers
    pub fn allows_transfers(&self) -> bool {
        matches!(self, Self::Active)
    }
}

// =============================================================================
// BYTES CONSTANTS - For comparison
// =============================================================================

/// KYC credential bytes (null-terminated)
pub const KYC_BYTES: [u8; MAX_CREDENTIAL_TYPE_LEN] = *b"kyc\0\0\0\0\0\0\0\0\0";

/// AML credential bytes (null-terminated)
pub const AML_BYTES: [u8; MAX_CREDENTIAL_TYPE_LEN] = *b"aml\0\0\0\0\0\0\0\0\0";

/// Both credential bytes (null-terminated)
pub const BOTH_BYTES: [u8; MAX_CREDENTIAL_TYPE_LEN] = *b"both\0\0\0\0\0\0\0";

/// Active status bytes (null-terminated)
pub const ACTIVE_BYTES: [u8; MAX_CREDENTIAL_STATUS_LEN] = *b"active\0\0\0\0\0";

/// Suspended status bytes (null-terminated)
pub const SUSPENDED_BYTES: [u8; MAX_CREDENTIAL_STATUS_LEN] = *b"suspended\0";

/// Revoked status bytes (null-terminated)
pub const REVOKED_BYTES: [u8; MAX_CREDENTIAL_STATUS_LEN] = *b"revoked\0";

// =============================================================================
// STRUCTS - On-chain data structures
// =============================================================================

/// Credential account - stores individual credential information
///
/// PDA Seeds: [b"credential", user_did]
/// Size: 256 bytes (estimated)
///
/// Fields:
/// - user_did: Decentralized Identifier (64 bytes)
/// - credential_hash: SHA-256 hash of credential (32 bytes)
/// - credential_type: Type of credential (16 bytes)
/// - status: Current status (16 bytes)
/// - algorithm_version: Algorithm used for signing (32 bytes)
/// - metadata: Optional metadata (128 bytes)
/// - expiry: Expiration timestamp (8 bytes)
/// - created_at: Creation timestamp (8 bytes)
/// - bump: PDA bump seed (1 byte)
#[account]
#[derive(Debug)]
pub struct Credential {
    /// Decentralized Identifier (DID) of credential owner
    /// This is a unique identifier for the user's identity
    pub user_did: [u8; 64],

    /// SHA-256 hash of the actual credential data
    /// The actual credential is stored off-chain; only hash is on-chain
    pub credential_hash: [u8; 32],

    /// Type of credential (KYC, AML, or Both)
    pub credential_type: [u8; 16],

    /// Current status of the credential
    pub status: [u8; 16],

    /// Version of the signing algorithm used
    /// Format: "Ed25519-v1", "PostQuantum-v1", etc.
    pub algorithm_version: [u8; 32],

    /// Optional metadata (can store issuer info, location, etc.)
    pub metadata: [u8; 128],

    /// Expiration timestamp (Unix timestamp in seconds)
    pub expiry: u64,

    /// Creation timestamp (Unix timestamp in seconds)
    pub created_at: u64,

    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl Credential {
    /// Create a new credential instance (in memory)
    pub fn new(
        user_did: [u8; 64],
        credential_hash: [u8; 32],
        credential_type: CredentialType,
        algorithm_version: [u8; 32],
        expiry_seconds: u64,
        now: i64,
    ) -> Self {
        Self {
            user_did,
            credential_hash,
            credential_type: credential_type.to_bytes(),
            status: CredentialStatus::ACTIVE_BYTES,
            algorithm_version,
            metadata: [0u8; 128],
            expiry: (now as u64) + expiry_seconds,
            created_at: (now as u64),
            bump: 0, // Will be set by Anchor during PDA init
        }
    }

    /// Compute SHA-256 hash of credential
    pub fn compute_hash(
        user_did: &[u8; 64],
        credential_type: CredentialType,
        timestamp: i64,
    ) -> [u8; 32] {
        use sha3::{Digest, Keccak256};

        let mut hasher = Keccak256::new();
        hasher.update(user_did);
        hasher.update(credential_type.as_str().as_bytes());
        hasher.update(timestamp.to_le_bytes());

        let result = hasher.finalize();
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&result[..32]);
        hash
    }

    /// Check if credential is expired
    pub fn is_expired(&self, current_timestamp: i64) -> bool {
        current_timestamp > (self.expiry as i64)
    }

    /// Check if credential is active (not expired and status is active)
    pub fn is_active(&self) -> bool {
        self.status == CredentialStatus::ACTIVE_BYTES
            && !self.is_expired(Clock::get().unwrap().unix_timestamp)
    }

    /// Check if credential is revoked
    pub fn is_revoked(&self) -> bool {
        self.status == CredentialStatus::REVOKED_BYTES
    }

    /// Check if credential matches expected type
    pub fn matches_type(&self, expected: CredentialType) -> bool {
        self.credential_type == expected.to_bytes()
    }

    /// Get credential_id (hash of user_did for efficient lookup)
    pub fn credential_id(&self) -> [u8; 32] {
        use anchor_lang::SolanaDigest;
        self.user_did.to_digest::<sha3::Keccak256>()
    }
}

/// Credential issuer state - global state for the program
///
/// PDA Seeds: [b"issuer"]
/// Size: ~80 bytes
///
/// Fields:
/// - authority: Admin authority
/// - credential_count: Total number of credentials issued
/// - bump: PDA bump seed
#[account]
#[derive(Debug)]
pub struct CredentialIssuerState {
    /// Authority that can manage credentials
    pub authority: Pubkey,

    /// Total number of credentials issued (counter)
    pub credential_count: u64,

    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl CredentialIssuerState {
    /// Initialize new state
    pub fn new(authority: Pubkey, bump: u8) -> Self {
        Self {
            authority,
            credential_count: 0,
            bump,
        }
    }
}

// =============================================================================
// MODULE EXPORTS
// =============================================================================

pub use states::*;
