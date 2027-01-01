// =============================================================================
// CREDENTIAL ISSUER PROGRAM - Main Program
// =============================================================================
//
// This program manages the issuance, verification, and revocation of credentials
// on Solana using Token-2022 compatible PDAs.
//
// Features:
// - Issue credentials with KYC, AML, or both types
// - Verify credentials before transfers
// - Revoke credentials when necessary
// - Suspend and resume credentials
// - Track credential expiration
//
// PDA Architecture:
// - CredentialIssuerState: [b"issuer"] - Global program state
// - Credential: [b"credential", user_did] - Individual credential record
//
// Rust Basics for Python/Go/PHP/Perl Developers:
// -----------------------------------------------
//
// 1. #[program] (like Python @app.route):
//    - Marks module as containing instruction handlers
//    - Each pub fn inside is an on-chain instruction
//    - Similar to Flask route decorators
//
// 2. #[derive(Accounts)]:
//    - Like Python dataclass for account validation
//    - Anchor automatically validates account types and relations
//    - Each field is an account that will be validated
//
// 3. require! macro:
//    - Like Python assert but for Solana programs
//    - require!(condition, ErrorCode::SomeError)
//    - If condition is false, program reverts with error
//
// 4. emit!(EventName):
//    - Like Python logging
//    - Events visible in transaction logs
//    - Off-chain listeners can index events
//
// 5. Result<T>:
//    - Like Python Optional[Tuple[bool, str]]
//    - Ok(value) = success
//    - Err(error) = failure
//    - Use ? to propagate errors

#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]

// =============================================================================
// MODULES
// =============================================================================

pub mod errors;
pub mod events;
pub mod pdas;
pub mod states;
pub mod contexts;

#[cfg(test)]
mod tests;

// Re-export all public items
pub use errors::ErrorCode;
pub use events::*;
pub use pdas::*;
pub use states::*;
pub use contexts::*;

// =============================================================================
// IMPORTS
// =============================================================================

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use sha3::{Digest, Keccak256};

// =============================================================================
// PROGRAM DECLARATION
// =============================================================================

// This macro registers the program on Solana
// It must match the public key from Anchor.toml
declare_id!("F6CUhcV8WoRSRYaksPpCwYdNcPyi15TNc1dPUjimoXFz");

// =============================================================================
// PROGRAM MODULE
// =============================================================================

#[program]
pub mod credential_issuer {
    use super::*;

    // =========================================================================
    // INSTRUCTION: initialize
    // =========================================================================
    // Initialize the credential issuer program

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let issuer = &mut ctx.accounts.issuer;
        issuer.authority = ctx.accounts.authority.key();
        issuer.credential_count = 0;
        issuer.bump = ctx.bumps.issuer;

        emit!(IssuerInitialized {
            initialized_by: ctx.accounts.authority.key(),
            initialized_at: Clock::get()?.unix_timestamp,
            default_expiry_seconds: DEFAULT_EXPIRY_SECONDS,
            registered_programs: 0,
        });

        msg!("Credential issuer initialized by {}", issuer.authority);
        Ok(())
    }

    // =========================================================================
    // INSTRUCTION: issue_credential
    // =========================================================================
    // Issue a new credential for a user

    pub fn issue_credential(
        ctx: Context<IssueCredential>,
        user_did: [u8; 64],
        credential_type: [u8; 16],
        algorithm_version: [u8; 32],
        metadata: Option<[u8; 128]>,
        expiry_seconds: Option<u64>,
    ) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let issuer = &mut ctx.accounts.issuer;
        let credential = &mut ctx.accounts.credential;

        // Validate credential type
        require!(
            credential_type == KYC_BYTES
                || credential_type == AML_BYTES
                || credential_type == BOTH_BYTES,
            ErrorCode::InvalidCredentialType
        );

        // Compute credential hash
        let credential_hash = compute_credential_hash(&user_did, &credential_type, now);

        // Set default expiry if not provided
        let expiry = match expiry_seconds {
            Some(s) => s,
            None => {
                if credential_type == AML_BYTES {
                    AML_DEFAULT_EXPIRY_SECONDS
                } else {
                    DEFAULT_EXPIRY_SECONDS
                }
            }
        };

        // Initialize credential
        credential.user_did = user_did;
        credential.credential_hash = credential_hash;
        credential.credential_type = credential_type;
        credential.status = ACTIVE_BYTES;
        credential.algorithm_version = algorithm_version;
        credential.expiry = (now as u64) + expiry;
        credential.created_at = now as u64;
        credential.bump = ctx.bumps.credential;

        if let Some(meta) = metadata {
            credential.metadata = meta;
        }

        // Update issuer state
        issuer.credential_count += 1;

        // Emit event
        emit!(CredentialIssued {
            user_did,
            credential_hash,
            credential_type,
            algorithm_version,
            issued_at: now,
            expires_at: credential.expiry as i64,
            issued_by: ctx.accounts.authority.key(),
        });

        msg!(
            "Credential issued for DID {:?} (type: {:?}, hash: {:?})",
            user_did,
            String::from_utf8_lossy(&credential_type),
            credential_hash
        );

        Ok(())
    }

    // =========================================================================
    // INSTRUCTION: verify_credential
    // =========================================================================
    // Verify that a credential is valid and active

    pub fn verify_credential(ctx: Context<VerifyCredential>) -> Result<()> {
        let credential = &ctx.accounts.credential;
        let now = Clock::get()?.unix_timestamp;

        // Check status is active
        require!(
            credential.status == ACTIVE_BYTES,
            ErrorCode::CredentialNotActive
        );

        // Check not expired
        require!(
            !credential.is_expired(now),
            ErrorCode::CredentialExpired
        );

        // Emit verification event
        emit!(CredentialVerified {
            user_did: credential.user_did,
            credential_hash: credential.credential_hash,
            credential_type: credential.credential_type,
            verified_at: now,
            verified_by: ctx.accounts.authority.key(),
        });

        msg!(
            "Credential verified for DID {:?} (type: {:?})",
            credential.user_did,
            String::from_utf8_lossy(&credential.credential_type)
        );

        Ok(())
    }

    // =========================================================================
    // INSTRUCTION: revoke_credential
    // =========================================================================
    // Revoke a credential

    pub fn revoke_credential(
        ctx: Context<RevokeCredential>,
        user_did: [u8; 64],
        reason: [u8; 8],
        notes: Option<[u8; 32]>,
    ) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let issuer = &mut ctx.accounts.issuer;
        let credential = &mut ctx.accounts.credential;

        // Check authority
        require!(
            issuer.authority == ctx.accounts.authority.key(),
            ErrorCode::Unauthorized
        );

        // Verify credential exists and matches DID
        require!(
            credential.user_did == user_did,
            ErrorCode::CredentialNotFound
        );

        // Check current status (can only revoke active or suspended)
        require!(
            credential.status == ACTIVE_BYTES || credential.status == SUSPENDED_BYTES,
            ErrorCode::CredentialNotActive
        );

        // Update status to revoked
        credential.status = REVOKED_BYTES;

        // Store reason and notes
        // Note: In production, you might want a separate reason field
        // This is simplified for now

        // Emit event
        emit!(CredentialRevoked {
            user_did: credential.user_did,
            credential_hash: credential.credential_hash,
            reason,
            notes: notes.unwrap_or([0u8; 32]),
            revoked_at: now,
            revoked_by: ctx.accounts.authority.key(),
            reversible: false,
        });

        msg!(
            "Credential revoked for DID {:?} by authority {:?}",
            credential.user_did,
            ctx.accounts.authority.key()
        );

        Ok(())
    }

    // =========================================================================
    // INSTRUCTION: suspend_credential
    // =========================================================================
    // Suspend a credential temporarily

    pub fn suspend_credential(
        ctx: Context<SuspendCredential>,
        user_did: [u8; 64],
        reason: [u8; 8],
        suspension_duration: u64,
        notes: Option<[u8; 32]>,
    ) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let issuer = &mut ctx.accounts.issuer;
        let credential = &mut ctx.accounts.credential;

        // Check authority
        require!(
            issuer.authority == ctx.accounts.authority.key(),
            ErrorCode::Unauthorized
        );

        // Verify credential exists and matches DID
        require!(
            credential.user_did == user_did,
            ErrorCode::CredentialNotFound
        );

        // Check current status (can only suspend active)
        require!(
            credential.status == ACTIVE_BYTES,
            ErrorCode::CredentialNotActive
        );

        // Calculate suspension end time
        let suspended_until = now + (suspension_duration as i64);

        // Update status to suspended
        credential.status = SUSPENDED_BYTES;

        // Emit event
        emit!(CredentialSuspended {
            user_did: credential.user_did,
            credential_hash: credential.credential_hash,
            reason,
            notes: notes.unwrap_or([0u8; 32]),
            suspended_at: now,
            suspended_until,
            suspended_by: ctx.accounts.authority.key(),
        });

        msg!(
            "Credential suspended for DID {:?} for {} seconds by authority {:?}",
            credential.user_did,
            suspension_duration,
            ctx.accounts.authority.key()
        );

        Ok(())
    }

    // =========================================================================
    // INSTRUCTION: resume_credential
    // =========================================================================
    // Resume a suspended credential

    pub fn resume_credential(
        ctx: Context<ResumeCredential>,
        user_did: [u8; 64],
    ) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let issuer = &mut ctx.accounts.issuer;
        let credential = &mut ctx.accounts.credential;

        // Check authority
        require!(
            issuer.authority == ctx.accounts.authority.key(),
            ErrorCode::Unauthorized
        );

        // Verify credential exists and matches DID
        require!(
            credential.user_did == user_did,
            ErrorCode::CredentialNotFound
        );

        // Check current status (can only resume suspended)
        require!(
            credential.status == SUSPENDED_BYTES,
            ErrorCode::CredentialNotActive
        );

        // Update status to active
        credential.status = ACTIVE_BYTES;

        // Emit event
        emit!(CredentialResumed {
            user_did: credential.user_did,
            credential_hash: credential.credential_hash,
            resumed_at: now,
            resumed_by: ctx.accounts.authority.key(),
        });

        msg!(
            "Credential resumed for DID {:?} by authority {:?}",
            credential.user_did,
            ctx.accounts.authority.key()
        );

        Ok(())
    }

    // =========================================================================
    // INSTRUCTION: renew_credential
    // =========================================================================
    // Renew a credential's expiry

    pub fn renew_credential(
        ctx: Context<RenewCredential>,
        user_did: [u8; 64],
        additional_days: u64,
    ) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let issuer = &mut ctx.accounts.issuer;
        let credential = &mut ctx.accounts.credential;

        // Check authority
        require!(
            issuer.authority == ctx.accounts.authority.key(),
            ErrorCode::Unauthorized
        );

        // Verify credential exists and matches DID
        require!(
            credential.user_did == user_did,
            ErrorCode::CredentialNotFound
        );

        // Check status (can only renew active)
        require!(
            credential.status == ACTIVE_BYTES,
            ErrorCode::CredentialNotActive
        );

        // Update expiry
        let additional_seconds = additional_days * 24 * 3600;
        credential.expiry = credential.expiry.saturating_add(additional_seconds);

        // Emit event
        emit!(CredentialRenewed {
            user_did: credential.user_did,
            credential_hash: credential.credential_hash,
            new_expiry_at: credential.expiry as i64,
            renewed_at: now,
            renewed_by: ctx.accounts.authority.key(),
        });

        msg!(
            "Credential renewed for DID {:?} for {} more days by authority {:?}",
            credential.user_did,
            additional_days,
            ctx.accounts.authority.key()
        );

        Ok(())
    }

    // =========================================================================
    // INSTRUCTION: get_credential
    // =========================================================================
    // Query credential data (read-only)

    pub fn get_credential(ctx: Context<GetCredential>) -> Result<Credential> {
        Ok((*ctx.accounts.credential).clone())
    }

    // =========================================================================
    // INSTRUCTION: get_issuer_state
    // =========================================================================
    // Query issuer state (read-only)

    pub fn get_issuer_state(ctx: Context<GetIssuerState>) -> Result<CredentialIssuerState> {
        Ok((*ctx.accounts.issuer).clone())
    }
}

// Helper function to compute credential hash
fn compute_credential_hash(
    user_did: &[u8; 64],
    credential_type: &[u8; 16],
    timestamp: i64,
) -> [u8; 32] {
    let mut hasher = Keccak256::new();
    hasher.update(user_did);
    hasher.update(credential_type);
    hasher.update(timestamp.to_le_bytes());

    let result = hasher.finalize();
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&result[..32]);
    hash
}
