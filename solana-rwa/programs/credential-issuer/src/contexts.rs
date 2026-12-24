// =============================================================================
// CREDENTIAL ISSUER PROGRAM - Context/Accounts  
// =============================================================================

use anchor_lang::prelude::*;
use crate::states::{Credential, CredentialIssuerState};
use crate::errors::ErrorCode;

// =============================================================================
// INITIALIZE CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        seeds = [b"issuer"],
        bump,
        space = 8 + std::mem::size_of::<CredentialIssuerState>(),
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

// =============================================================================
// ISSUE_CREDENTIAL CONTEXT  
// =============================================================================

#[derive(Accounts)]
#[instruction(credential_hash: [u8; 32])]
pub struct IssueCredential<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    #[account(
        init,
        payer = payer,
        seeds = [b"credential", credential_hash.as_ref()],
        bump,
        space = 8 + std::mem::size_of::<Credential>(),
    )]
    pub credential: Account<'info, Credential>,

    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

// =============================================================================
// VERIFY_CREDENTIAL CONTEXT
// =============================================================================

#[derive(Accounts)]
#[instruction(credential_hash: [u8; 32], user_did: [u8; 64])]
pub struct VerifyCredential<'info> {
    #[account(
        seeds = [b"credential", credential_hash.as_ref()],
        bump,
        constraint = credential.user_did == user_did @ ErrorCode::InvalidCredential,
    )]
    pub credential: Account<'info, Credential>,

    pub authority: Signer<'info>,
}

// =============================================================================
// REVOKE_CREDENTIAL CONTEXT
// =============================================================================

#[derive(Accounts)]
#[instruction(credential_hash: [u8; 32])]
pub struct RevokeCredential<'info> {
    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    #[account(
        mut,
        seeds = [b"credential", credential_hash.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, Credential>,

    pub authority: Signer<'info>,
}

// =============================================================================
// SUSPEND_CREDENTIAL CONTEXT
// =============================================================================

#[derive(Accounts)]
#[instruction(credential_hash: [u8; 32])]
pub struct SuspendCredential<'info> {
    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    #[account(
        mut,
        seeds = [b"credential", credential_hash.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, Credential>,

    pub authority: Signer<'info>,
}

// =============================================================================
// RESUME_CREDENTIAL CONTEXT
// =============================================================================

#[derive(Accounts)]
#[instruction(credential_hash: [u8; 32])]
pub struct ResumeCredential<'info> {
    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    #[account(
        mut,
        seeds = [b"credential", credential_hash.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, Credential>,

    pub authority: Signer<'info>,
}

// =============================================================================
// RENEW_CREDENTIAL CONTEXT
// =============================================================================

#[derive(Accounts)]
#[instruction(credential_hash: [u8; 32])]
pub struct RenewCredential<'info> {
    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    #[account(
        mut,
        seeds = [b"credential", credential_hash.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, Credential>,

    pub authority: Signer<'info>,
}

// =============================================================================
// GET_CREDENTIAL CONTEXT
// =============================================================================

#[derive(Accounts)]
#[instruction(credential_hash: [u8; 32])]
pub struct GetCredential<'info> {
    #[account(
        seeds = [b"credential", credential_hash.as_ref()],
        bump,
    )]
    pub credential: Account<'info, Credential>,

    pub authority: Signer<'info>,
}

// =============================================================================
// GET_ISSUER_STATE CONTEXT
// =============================================================================

#[derive(Accounts)]
pub struct GetIssuerState<'info> {
    #[account(
        seeds = [b"issuer"],
        bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    pub authority: Signer<'info>,
}
