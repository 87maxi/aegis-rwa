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
/// * `(Pubkey, u8)` - PDA pubkey and bump seed tuple
///
/// # Example (no-_run)
/// ```rust,no_run
/// use anchor_lang::prelude::Pubkey;
///
/// // This example requires a valid program_id
/// // let (issuer_pda, bump) = derive_issuer_pda(&program_id);
/// ```
pub fn derive_issuer_pda(program_id: &Pubkey) -> (Pubkey, u8) {
    let seeds: &[&[u8]] = &[&b"issuer"[..]];
    Pubkey::find_program_address(seeds, program_id)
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
/// # Example (no-_run)
/// ```rust,no_run
/// use anchor_lang::prelude::Pubkey;
///
/// // This example requires a valid program_id and user_did
/// // let did: [u8; 64] = [0u8; 64];
/// // let credential_pda = derive_credential_pda(&program_id, &did);
/// ```
pub fn derive_credential_pda(program_id: &Pubkey, user_did: &[u8; 64]) -> (Pubkey, u8) {
    let seeds: &[&[u8]] = &[&b"credential"[..], user_did];
    Pubkey::find_program_address(seeds, program_id)
}

// =============================================================================
// MODULE EXPORTS
// =============================================================================
