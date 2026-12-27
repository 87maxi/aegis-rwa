//! Identity Verifier - Error Definitions
//!
//! Error codes for the identity-verifier program.
//! Error codes range from 6200-6299

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    /// 6200 - Update authority not authorized
    #[msg("Unauthorized: Only the update authority can update the root")]
    Unauthorized,

    /// 6201 - Update interval too short
    #[msg("Update interval too short: must wait at least 1 hour between updates")]
    UpdateTooFrequent,

    /// 6202 - Proof too long
    #[msg("Proof too long: maximum depth is 20 (1M identities)")]
    ProofTooLong,

    /// 6203 - Empty proof
    #[msg("Proof cannot be empty")]
    EmptyProof,

    /// 6204 - Invalid leaf
    #[msg("Invalid leaf: must be 32 bytes")]
    InvalidLeaf,

    /// 6205 - Index out of bounds
    #[msg("Index out of bounds: must be less than 2^proof_length")]
    IndexOutOfBounds,

    /// 6206 - Proof verification failed
    #[msg("Proof verification failed: computed root does not match")]
    ProofInvalid,

    /// 6207 - Maximum identities reached
    #[msg("Maximum identity registry capacity reached")]
    RegistryFull,

    /// 6208 - Duplicate identity
    #[msg("Identity already registered")]
    DuplicateIdentity,

    /// 6209 - Identity not found
    #[msg("Identity not found in registry")]
    IdentityNotFound,
}
