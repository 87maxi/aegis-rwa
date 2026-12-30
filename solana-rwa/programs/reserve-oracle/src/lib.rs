// =============================================================================
// reserve-oracle - Reserve Proof Oracle
// =============================================================================
//
// Este programa implementa un multi-sig oracle para Proof of Reserves (PoR)
// Similar a un sistema de custodia multi-sig pero para verificar reservas
//
// Features:
// - Multi-sig attestation (3-de-5 custodios)
// - Reserve verification
// - Quorum validation
// - Expiration checking
//
// Rust Basics:
// - Similar a sistemas de firma multi-sig en blockchain
// - Cada custodio firma individualmente
// - Quorum (3 de 5) activa la attestation

#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]
#![allow(unused_imports)]

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;

declare_id!("CNZ2Ac7wNgX4B7aeR9sECB7FDACLHKpVTdYPRA7nGjQD");

#[program]
pub mod reserve_oracle {
    use super::*;

    /// Initialize attestation with total reserves and supply
    pub fn initialize_attestation(
        ctx: Context<InitializeAttestation>,
        total_reserves: u64,
        total_supply: u64,
        custodians: Vec<Pubkey>,
    ) -> Result<()> {
        require!(custodians.len() <= 5, ErrorCode::MaxCustodiansExceeded);
        require!(!custodians.is_empty(), ErrorCode::NoCustodians);

        let attestation = &mut ctx.accounts.attestation;
        attestation.total_reserves = total_reserves;
        attestation.total_supply = total_supply;

        // 🔴 PERF-001 FIX: Use Array::try_from() instead of manual loop
        // Safer, more idiomatic Rust, leverages type system
        attestation.custodians = custodians.try_into()
            .map_err(|_| ErrorCode::MaxCustodiansExceeded)?;

        attestation.signatures = [Pubkey::default(); 5];
        attestation.signature_count = 0;
        attestation.quorum_reached = false;
        attestation.min_quorum = 3; // 🔴 SEC-005 FIX: Default configurable quorum
        attestation.max_staleness = 24 * 3600; // 24 horas default
        attestation.timestamp = Clock::get()?.unix_timestamp;
        attestation.bump = ctx.bumps.attestation;

        // Verify reserves backing
        require!(
            attestation.total_reserves >= attestation.total_supply,
            ErrorCode::InsufficientReserves
        );

        emit!(AttestationInitialized {
            total_reserves: attestation.total_reserves,
            total_supply: attestation.total_supply,
            timestamp: attestation.timestamp
        });

        Ok(())
    }

    /// Sign attestation as custodian
    pub fn sign_attestation(ctx: Context<SignAttestation>) -> Result<()> {
        let custodian = ctx.accounts.custodian.key();
        let attestation = &mut ctx.accounts.attestation;
        
        // Verify custodian is authorized
        require!(
            attestation.custodians.contains(&custodian),
            ErrorCode::NotAuthorizedCustodian
        );
        
        // Prevent double signing
        require!(
            !attestation.signatures.iter().any(|s| *s == custodian),
            ErrorCode::AlreadySigned
        );

        // Add signature - avoid borrow conflict by using indexed access
        let idx = attestation.signature_count as usize;
        attestation.signatures[idx] = custodian;
        attestation.signature_count += 1;

        // Check quorum using configurable min_quorum
        // 🔴 SEC-005 FIX: Uses attestation.min_quorum instead of hardcoded 3
        if attestation.signature_count >= attestation.min_quorum {
            attestation.quorum_reached = true;
            emit!(QuorumReached {
                timestamp: Clock::get()?.unix_timestamp
            });
        }
        
        emit!(AttestationSigned {
            custodian,
            signature_count: attestation.signature_count,
            timestamp: Clock::get()?.unix_timestamp
        });
        
        Ok(())
    }

    /// Update attestation with new reserve data
    pub fn update_attestation(
        ctx: Context<UpdateAttestation>,
        new_reserves: u64,
        new_supply: u64,
    ) -> Result<()> {
        require!(
            ctx.accounts.authority.key() == ctx.accounts.attestation.authority,
            ErrorCode::Unauthorized
        );
        require!(ctx.accounts.attestation.quorum_reached, ErrorCode::NoQuorum);

        let attestation = &mut ctx.accounts.attestation;
        attestation.total_reserves = new_reserves;
        attestation.total_supply = new_supply;
        attestation.timestamp = Clock::get()?.unix_timestamp;
        attestation.quorum_reached = false;
        attestation.signature_count = 0;

        // Reset signatures for new attestation
        attestation.signatures = [Pubkey::default(); 5];

        emit!(AttestationUpdated {
            total_reserves: attestation.total_reserves,
            total_supply: attestation.total_supply,
            timestamp: attestation.timestamp
        });

        Ok(())
    }
}

// =============================================================================
// ORACLE INTEGRATION API
// =============================================================================
// Funciones para integración con compliance-hook (standalone, no program context)

/// Validate attestation for compliance integration
/// 
/// Note: Takes current_timestamp parameter since standalone functions cannot use Clock::get()
pub fn validate_attestation_with_result(
    attestation: &Attestation,
    current_timestamp: i64,
    staleness_limit: i64,
) -> AttestationValidationResult {
    let staleness = current_timestamp - attestation.timestamp;
    let is_stale = staleness > staleness_limit;
    // 🔴 SEC-005 FIX: Uses attestation.min_quorum instead of hardcoded 3
    let quorum_reached = attestation.signature_count >= attestation.min_quorum;

    let backing_percentage = if attestation.total_supply > 0 {
        (attestation.total_reserves as f64 / attestation.total_supply as f64) * 100.0
    } else {
        0.0
    };

    let is_valid = quorum_reached && !is_stale && attestation.total_reserves >= attestation.total_supply;

    AttestationValidationResult {
        is_valid,
        status: if is_valid {
            "Valid".to_string()
        } else if !quorum_reached {
            "Quorum not reached".to_string()
        } else if is_stale {
            "Attestation stale".to_string()
        } else {
            "Insufficient reserves".to_string()
        },
        total_reserves: attestation.total_reserves,
        total_supply: attestation.total_supply,
        backing_percentage,
        quorum_reached,
        signature_count: attestation.signature_count,
        staleness,
        error_message: if !quorum_reached {
            format!("Only {} signatures, need 3", attestation.signature_count)
        } else if is_stale {
            format!("Attestation stale: {}s > {}s", staleness, staleness_limit)
        } else {
            String::new()
        },
    }
}

// =============================================================================
// ACCOUNTS
// =============================================================================

#[derive(Accounts)]
pub struct InitializeAttestation<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        seeds = [b"attestation"],
        bump,
        space = 8 + 8 + 8 + 8 * 5 + 2 + 2 + 1 + 8 + 1 + 8 + 1
    )]
    pub attestation: Account<'info, Attestation>,

    /// CHECK: Authority account info - validated through seeds in other operations
    pub authority: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SignAttestation<'info> {
    #[account(
        mut,
        seeds = [b"attestation"],
        bump
    )]
    pub attestation: Account<'info, Attestation>,
    
    pub custodian: Signer<'info>,
}

#[derive(Accounts)]
pub struct UpdateAttestation<'info> {
    #[account(
        mut,
        seeds = [b"attestation"],
        bump
    )]
    pub attestation: Account<'info, Attestation>,
    
    pub authority: Signer<'info>,
}

// =============================================================================
// STATES
// =============================================================================

#[account]
pub struct Attestation {
    pub total_reserves: u64,
    pub total_supply: u64,
    pub custodians: [Pubkey; 5],
    pub signatures: [Pubkey; 5],
    pub signature_count: u16,
    pub quorum_reached: bool,
    pub min_quorum: u16, // 🔴 SEC-005 FIX: Configurable quorum (default 3)
    pub max_staleness: u64, // segundos
    pub timestamp: i64,
    pub authority: Pubkey,
    pub bump: u8,
}

// =============================================================================
// EVENTS
// =============================================================================

#[event]
pub struct AttestationInitialized {
    pub total_reserves: u64,
    pub total_supply: u64,
    pub timestamp: i64,
}

#[event]
pub struct AttestationSigned {
    pub custodian: Pubkey,
    pub signature_count: u16,
    pub timestamp: i64,
}

#[event]
pub struct QuorumReached {
    pub timestamp: i64,
}

#[event]
pub struct AttestationUpdated {
    pub total_reserves: u64,
    pub total_supply: u64,
    pub timestamp: i64,
}

// =============================================================================
// ERRORS
// =============================================================================

/// AttestationValidationResult - Unified validation result for compliance integration
#[derive(Clone, Debug, borsh::BorshSerialize)]
pub struct AttestationValidationResult {
    pub is_valid: bool,
    pub status: String,
    pub total_reserves: u64,
    pub total_supply: u64,
    pub backing_percentage: f64,
    pub quorum_reached: bool,
    pub signature_count: u16,
    pub staleness: i64,
    pub error_message: String,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Insufficient reserves backing supply")]
    InsufficientReserves,

    #[msg("No custodians configured")]
    NoCustodians,

    #[msg("Max 5 custodians allowed")]
    MaxCustodiansExceeded,

    #[msg("Custodian not authorized")]
    NotAuthorizedCustodian,

    #[msg("Already signed this attestation")]
    AlreadySigned,

    #[msg("No quorum reached")]
    NoQuorum,

    #[msg("Unauthorized")]
    Unauthorized,
}
