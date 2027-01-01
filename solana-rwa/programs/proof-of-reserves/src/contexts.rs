//! Proof of Reserves - Account Contexts

use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;

// Re-export types from states module
pub use crate::states::{ProofOfReservesState, ReserveAttestation};

/// Submit attestation context
#[derive(Accounts)]
pub struct SubmitAttestation<'info> {
    /// Attestation account (will be created or loaded)
    #[account(
        init,
        payer = payer,
        seeds = [b"attestation"],
        bump,
        space = 8 + std::mem::size_of::<ReserveAttestation>(),
    )]
    pub attestation: Account<'info, ReserveAttestation>,

    /// Payer account
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Attester authority
    pub attester: Signer<'info>,

    /// System program (required for init)
    pub system_program: Program<'info, System>,
}

/// Verify proof context
#[derive(Accounts)]
pub struct VerifyProof<'info> {
    /// Merkle root state (for root comparison)
    #[account(seeds = [b"merkle_root"], bump)]
    pub merkle_root: Account<'info, MerkleRootState>,
}

/// Get health status context
#[derive(Accounts)]
pub struct GetReservesHealth<'info> {
    /// Attestation account
    #[account(seeds = [b"attestation"], bump)]
    pub attestation: Account<'info, ReserveAttestation>,
}

/// Approve attestation context
#[derive(Accounts)]
pub struct ApproveAttestation<'info> {
    /// Attestation account
    #[account(mut, seeds = [b"attestation"], bump)]
    pub attestation: Account<'info, ReserveAttestation>,

    /// Approver authority
    pub approver: Signer<'info>,
}

/// Submit attestation PDA context
#[derive(Accounts)]
pub struct SubmitAttestationPda<'info> {
    /// Attestation account
    #[account(
        init,
        payer = payer,
        seeds = [b"attestation", attester.key().as_ref()],
        bump,
        space = 8 + std::mem::size_of::<ReserveAttestation>(),
    )]
    pub attestation: Account<'info, ReserveAttestation>,

    /// Payer account
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Attester authority
    pub attester: Signer<'info>,

    /// System program (required for init)
    pub system_program: Program<'info, System>,
}

/// Initialize state context
#[derive(Accounts)]
pub struct Initialize<'info> {
    /// State account
    #[account(
        init,
        payer = payer,
        seeds = [b"proof_state"],
        bump,
        space = 8 + std::mem::size_of::<ProofOfReservesState>(),
    )]
    pub state: Account<'info, ProofOfReservesState>,

    /// Payer account
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Authority
    pub authority: Signer<'info>,

    /// System program (required for init)
    pub system_program: Program<'info, System>,
}

/// Merkle root state for proof verification
#[account]
pub struct MerkleRootState {
    /// Merkle root hash
    pub root: [u8; 32],
    /// Last update timestamp
    pub last_updated: i64,
    /// Bump seed
    pub bump: u8,
}

impl MerkleRootState {
    pub const SIZE: usize = 32 + 8 + 1;
}
