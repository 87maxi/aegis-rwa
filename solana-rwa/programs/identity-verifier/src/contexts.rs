//! Identity Verifier - Account Contexts
//!
//! Account structures and constraints for each instruction

use anchor_lang::prelude::*;

// =============================================================================
// MERKLE ROOT STATE
// =============================================================================

/// State account storing the current Merkle root
///
/// Seeds: [b"merkle_root"]
/// Size: ~64 bytes (minimal for GDPR compliance)
#[account]
pub struct MerkleRootState {
    /// Current Merkle root (32 bytes)
    pub root: [u8; 32],
    /// Last update timestamp (Unix timestamp)
    pub last_updated: i64,
    /// PDA bump seed
    pub bump: u8,
    /// Authority authorized to update the root
    pub update_authority: Pubkey,
}

impl MerkleRootState {
    /// Create a new MerkleRootState
    pub fn new(root: [u8; 32], update_authority: Pubkey, bump: u8) -> Self {
        Self {
            root,
            last_updated: 0,
            bump,
            update_authority,
        }
    }

    /// Check if the state is initialized
    pub fn is_initialized(&self) -> bool {
        self.root != [0u8; 32] || self.update_authority != Pubkey::default()
    }
}

// =============================================================================
// UPDATE ROOT CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct UpdateRoot<'info> {
    /// Merkle root state account (will be updated)
    #[account(
        mut,
        seeds = [b"merkle_root"],
        bump,
    )]
    pub merkle_root: Account<'info, MerkleRootState>,

    /// Update authority (must sign and match stored authority)
    /// This is typically a PDA or the relayer's signer
    #[account(constraint = update_authority.key() == merkle_root.update_authority)]
    pub update_authority: Signer<'info>,
}

// =============================================================================
// VERIFY PROOF CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct VerifyProof<'info> {
    /// Merkle root state account (read-only)
    #[account(
        seeds = [b"merkle_root"],
        bump,
    )]
    pub merkle_root: Account<'info, MerkleRootState>,
}

// =============================================================================
// GET ROOT CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct GetRoot<'info> {
    /// Merkle root state account (read-only)
    #[account(
        seeds = [b"merkle_root"],
        bump,
    )]
    pub merkle_root: Account<'info, MerkleRootState>,
}

// =============================================================================
// IS REGISTERED CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct IsRegistered<'info> {
    /// Merkle root state account (read-only)
    #[account(
        seeds = [b"merkle_root"],
        bump,
    )]
    pub merkle_root: Account<'info, MerkleRootState>,
}
