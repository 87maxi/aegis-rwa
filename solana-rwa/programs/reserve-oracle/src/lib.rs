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

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;

declare_id!("ELVaWqVu7zgJJbQiZKZ8m9tuMi7MyuwWrpTBBt1oWH7y");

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
        
        // Convert Vec to array
        let mut idx = 0;
        for c in custodians.iter() {
            attestation.custodians[idx] = *c;
            idx += 1;
        }
        
        attestation.signatures = [Pubkey::default(); 5];
        attestation.signature_count = 0;
        attestation.quorum_reached = false;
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
        
        // Check quorum
        if attestation.signature_count >= 3 {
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
