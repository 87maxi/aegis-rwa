// =============================================================================
// CREDENTIAL ISSUER PROGRAM - Context/Accounts
// =============================================================================
//
// This module defines the account contexts for each instruction.
//
// Rust Basics:
// ------------
//
// 1. #[derive(Accounts)]:
//    - Like Python dataclass for transaction validation
//    - Anchor validates:
//      - Account types (Account<'info, T>, AccountLoader<'info, T>, etc.)
//      - Ownership (program ownership)
//      - Signers (must sign)
//      - Mutability (mut for write, no mut for read-only)
//      - Seeds (PDA derivation with bump)
//
// 2. Account Types:
//    - Signer<'info>: Must be a signer (has private key)
//    - AccountInfo<'info>: Generic account
//    - Account<'info, T>: Owned account with type T
//    - AccountLoader<'info, T>: Movable account (can be closed)
//    - Program<'info, T>: Other program
//
// 3. Account Constraints:
//    - mut: Can modify account data
//    - seeds: PDA derivation seeds
//    - bump: PDA bump seed
//    - close: Return SOL to beneficiary
//    - init: Create new account
//
// 4. Account Order Matters:
//    - Signers first
//    - Then owned accounts (mut)
//    - Then owned accounts (immutable)
//    - Then external accounts
//    - Finally system_program

use anchor_lang::prelude::*;

// =============================================================================
// INITIALIZE CONTEXT
// =============================================================================

/// Context for initialize instruction
///
/// Accounts:
/// - payer: Must sign and pay for account creation
/// - issuer: Global state PDA (to be initialized)
/// - authority: Will become the admin authority
/// - system_program: Required for account creation
#[derive(Accounts)]
#[instruction(seed: u8)]
pub struct Initialize<'info> {
    /// Payer for account creation
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Global issuer state PDA
    /// Seeds: [b"issuer"]
    #[account(
        init,
        payer = payer,
        seeds = [b"issuer"],
        bump,
        space = 8 + std::mem::size_of::<CredentialIssuerState>(),
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    /// Authority (admin) of the issuer
    pub authority: Signer<'info>,

    /// System program
    pub system_program: Program<'info, System>,
}

// =============================================================================
// ISSUE_CREDENTIAL CONTEXT
// =============================================================================

/// Context for issue_credential instruction
///
/// Accounts:
/// - payer: Must sign and pay for credential account
/// - issuer: Global state (to update counter)
/// - credential: Credential PDA (to be initialized)
/// - authority: Admin authority who issues
/// - system_program: Required for account creation
#[derive(Accounts)]
#[instruction(seed: u8)]
pub struct IssueCredential<'info> {
    /// Payer for account creation
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Global issuer state (to update counter)
    #[account(
        mut,
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    /// Credential account (to be initialized)
    /// Seeds: [b"credential", user_did]
    #[account(
        init,
        payer = payer,
        seeds = [b"credential", user_did.as_ref()],
        bump,
        space = 8 + std::mem::size_of::<Credential>(),
    )]
    pub credential: Account<'info, Credential>,

    /// Authority who issues the credential
    pub authority: Signer<'info>,

    /// System program
    pub system_program: Program<'info, System>,
}

// =============================================================================
// VERIFY_CREDENTIAL CONTEXT
// =============================================================================

/// Context for verify_credential instruction
///
/// Accounts:
/// - credential: Credential to verify (read-only)
#[derive(Accounts)]
pub struct VerifyCredential<'info> {
    /// Credential account (read-only)
    #[account(
        seeds = [b"credential", user_did.as_ref()],
        bump,
    )]
    pub credential: Account<'info, Credential>,

    /// Authority who performs verification (must sign)
    pub authority: Signer<'info>,

    /// User DID (for PDA derivation)
    pub user_did: AccountInfo<'info>,
}

// =============================================================================
// REVOKE_CREDENTIAL CONTEXT
// =============================================================================

/// Context for revoke_credential instruction
///
/// Accounts:
/// - issuer: Global state (read-only for authority check)
/// - credential: Credential to revoke (to be updated)
/// - authority: Admin authority who revokes (must sign)
#[derive(Accounts)]
pub struct RevokeCredential<'info> {
    /// Global issuer state (for authority check)
    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    /// Credential account (to be revoked)
    #[account(
        mut,
        seeds = [b"credential", user_did.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, Credential>,

    /// Authority who revokes the credential (must sign)
    pub authority: Signer<'info>,

    /// User DID (for PDA derivation)
    pub user_did: AccountInfo<'info>,
}

// =============================================================================
// SUSPEND_CREDENTIAL CONTEXT
// =============================================================================

/// Context for suspend_credential instruction
///
/// Accounts:
/// - issuer: Global state (for authority check)
/// - credential: Credential to suspend (to be updated)
/// - authority: Admin authority who suspends (must sign)
#[derive(Accounts)]
pub struct SuspendCredential<'info> {
    /// Global issuer state (for authority check)
    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    /// Credential account (to be suspended)
    #[account(
        mut,
        seeds = [b"credential", user_did.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, Credential>,

    /// Authority who suspends the credential (must sign)
    pub authority: Signer<'info>,

    /// User DID (for PDA derivation)
    pub user_did: AccountInfo<'info>,
}

// =============================================================================
// RESUME_CREDENTIAL CONTEXT
// =============================================================================

/// Context for resume_credential instruction
///
/// Accounts:
/// - issuer: Global state (for authority check)
/// - credential: Credential to resume (to be updated)
/// - authority: Admin authority who resumes (must sign)
#[derive(Accounts)]
pub struct ResumeCredential<'info> {
    /// Global issuer state (for authority check)
    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    /// Credential account (to be resumed)
    #[account(
        mut,
        seeds = [b"credential", user_did.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, Credential>,

    /// Authority who resumes the credential (must sign)
    pub authority: Signer<'info>,

    /// User DID (for PDA derivation)
    pub user_did: AccountInfo<'info>,
}

// =============================================================================
// RENEW_CREDENTIAL CONTEXT
// =============================================================================

/// Context for renew_credential instruction
///
/// Accounts:
/// - issuer: Global state (for authority check)
/// - credential: Credential to renew (to be updated)
/// - authority: Admin authority who renews (must sign)
#[derive(Accounts)]
pub struct RenewCredential<'info> {
    /// Global issuer state (for authority check)
    #[account(
        seeds = [b"issuer"],
        bump = issuer.bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,

    /// Credential account (to be renewed)
    #[account(
        mut,
        seeds = [b"credential", user_did.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, Credential>,

    /// Authority who renews the credential (must sign)
    pub authority: Signer<'info>,

    /// User DID (for PDA derivation)
    pub user_did: AccountInfo<'info>,
}

// =============================================================================
// GET_CREDENTIAL CONTEXT
// =============================================================================

/// Context for get_credential instruction (read-only query)
///
/// Accounts:
/// - credential: Credential to query (read-only)
#[derive(Accounts)]
pub struct GetCredential<'info> {
    /// Credential account (read-only)
    #[account(
        seeds = [b"credential", user_did.as_ref()],
        bump,
    )]
    pub credential: Account<'info, Credential>,
}

// =============================================================================
// GET_ISSUER_STATE CONTEXT
// =============================================================================

/// Context for get_issuer_state instruction (read-only query)
///
/// Accounts:
/// - issuer: Global state to query (read-only)
#[derive(Accounts)]
pub struct GetIssuerState<'info> {
    /// Global issuer state (read-only)
    #[account(
        seeds = [b"issuer"],
        bump,
    )]
    pub issuer: Account<'info, CredentialIssuerState>,
}

// =============================================================================
// MODULE EXPORTS
// =============================================================================

pub use contexts::*;
