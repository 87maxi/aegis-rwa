// =============================================================================
// CREDENTIAL ISSUER PROGRAM - PDA Derivation
// =============================================================================
//
// This module contains PDA derivation helper functions.
//
// Rust Basics:
// ------------
//
// 1. Pubkey::find_program_address:
//    - Like Python hashlib + salt
//    - Takes seeds and program ID
//    - Returns (PDA, bump) tuple
//
// 2. Seeds:
//    - &[b"label", ...] - byte slices
//    - Each seed can be pub key, bytes, or string
//    - Order matters: [b"a", b"b"] != [b"b", b"a"]
//
// 3. PDA Seeds for this program:
//    - [b"issuer"] - Global issuer state
//    - [b"credential", user_did] - Individual credentials
//
// PDA Derivation Rules:
// ---------------------
// 1. Must use program ID as last "seed"
// 2. Must be deterministic (same seeds = same PDA)
// 3. Must use bump seed for valid Pubkey
// 4. Cannot control PDA directly (no private key)

use anchor_lang::prelude::*;

// =============================================================================
// GLOBAL ISSUER PDA
// =============================================================================

/// Derive the global issuer state PDA
///
/// Seeds: [b"issuer"]
///
/// # Arguments
/// * `program_id` - The program ID (from declare_id!)
///
/// # Returns
/// * `PdaInfo` - Contains PDA pubkey and bump seed
///
/// # Example
/// ```rust
/// let issuer_pda = derive_issuer_pda(&program_id);
/// // issuer_pda.pda -> PublicKey
/// // issuer_pda.bump -> u8
/// ```
pub fn derive_issuer_pda(program_id: &Pubkey) -> PdaInfo {
    let seeds = &[b"issuer"[..]];
    let (pda, bump) = Pubkey::find_program_address(seeds, program_id);

    PdaInfo { pda, bump }
}

// =============================================================================
// CREDENTIAL PDA
// =============================================================================

/// Derive a credential PDA for a specific user DID
///
/// Seeds: [b"credential", user_did]
///
/// # Arguments
/// * `program_id` - The program ID (from declare_id!)
/// * `user_did` - User's Decentralized Identifier (64 bytes)
///
/// # Returns
/// * `PdaInfo` - Contains PDA pubkey and bump seed
///
/// # Example
/// ```rust
/// let did: [u8; 64] = /* ... */;
/// let credential_pda = derive_credential_pda(&program_id, &did);
/// ```
pub fn derive_credential_pda(program_id: &Pubkey, user_did: &[u8; 64]) -> PdaInfo {
    let seeds = &[b"credential"[..], user_did];
    let (pda, bump) = Pubkey::find_program_address(seeds, program_id);

    PdaInfo { pda, bump }
}

// =============================================================================
// HELPER STRUCTS
// =============================================================================

/// PDA information structure
#[derive(Debug, Clone)]
pub struct PdaInfo {
    /// The derived PDA pubkey
    pub pda: Pubkey,

    /// The bump seed used to derive the PDA
    pub bump: u8,
}

impl PdaInfo {
    /// Create new PdaInfo
    pub fn new(pda: Pubkey, bump: u8) -> Self {
        Self { pda, bump }
    }

    /// Check if PDA is valid
    pub fn is_valid(&self) -> bool {
        self.pda != Pubkey::default() && self.bump < 256
    }
}

// =============================================================================
// MODULE EXPORTS
// =============================================================================

pub use pdas::*;
