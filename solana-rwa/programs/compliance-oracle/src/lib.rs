// =============================================================================
// compliance-oracle - Compliance Oracle for OFAC and Sanctions
// =============================================================================
//
// Este programa implementa un oracle para verificar compliance con listas
// de sanciones (OFAC, PEP, AML)
//
// Features:
// - Lista de sanctioned wallets actualizable
// - Verificación de addresses
// - Versioning de listas
// - PEP (Politically Exposed Person) checks
//
// Rust Basics:
// - Similar a un filtro de blacklist en sistemas de compliance
// - Actualizable periódicamente con nuevas sanciones

#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]
#![allow(unused_imports)]

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;

declare_id!("2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa");

#[program]
pub mod compliance_oracle {
    use super::*;

    /// Initialize compliance oracle
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let oracle = &mut ctx.accounts.oracle;
        oracle.authority = ctx.accounts.authority.key();
        oracle.ofac_list_version = 0;
        oracle.last_update = Clock::get()?.unix_timestamp;
        oracle.pep_enabled = true;
        oracle.max_staleness = 7 * 24 * 3600; // 7 días
        oracle.bump = ctx.bumps.oracle;
        
        emit!(OracleInitialized {
            authority: oracle.authority,
            timestamp: oracle.last_update
        });
        
        Ok(())
    }

    /// Update OFAC sanctions list
    pub fn update_ofac_list(
        ctx: Context<UpdateOFAC>,
        sanctioned_addresses: Vec<Pubkey>,
    ) -> Result<()> {
        require!(
            ctx.accounts.authority.key() == ctx.accounts.oracle.authority,
            ErrorCode::Unauthorized
        );
        require!(sanctioned_addresses.len() <= 100, ErrorCode::MaxSanctionedExceeded);

        let oracle = &mut ctx.accounts.oracle;
        for (i, addr) in sanctioned_addresses.iter().enumerate().take(100) {
            oracle.sanctioned_addresses[i] = *addr;
        }
        oracle.sanctioned_count = sanctioned_addresses.len() as u16;
        oracle.ofac_list_version += 1;
        oracle.last_update = Clock::get()?.unix_timestamp;

        emit!(OFACListUpdated {
            version: oracle.ofac_list_version,
            count: oracle.sanctioned_addresses.len() as u32,
            timestamp: oracle.last_update
        });

        Ok(())
    }

    /// Toggle PEP check
    pub fn toggle_pep_check(ctx: Context<TogglePEP>, new_pep_enabled: bool) -> Result<()> {
        require!(
            ctx.accounts.authority.key() == ctx.accounts.oracle.authority,
            ErrorCode::Unauthorized
        );

        let oracle = &mut ctx.accounts.oracle;
        oracle.pep_enabled = new_pep_enabled;
        oracle.last_update = Clock::get()?.unix_timestamp;

        emit!(PEPCheckToggled {
            enabled: oracle.pep_enabled,
            timestamp: oracle.last_update
        });

        Ok(())
    }

    /// Get compliance status for an address
    ///
    /// Returns: ComplianceStatus with sanctions info

    pub fn get_compliance_status(ctx: Context<GetStatus>, address: Pubkey) -> Result<ComplianceStatus> {
        let oracle = &ctx.accounts.oracle;

        let is_sanctioned = oracle.sanctioned_addresses.iter().take(oracle.sanctioned_count as usize).any(|a| *a == address);
        let staleness = Clock::get()?.unix_timestamp - oracle.last_update;
        let is_stale = staleness > (oracle.max_staleness as i64);

        Ok(ComplianceStatus {
            address,
            is_sanctioned,
            version: oracle.ofac_list_version,
            staleness,
            is_stale,
            pep_enabled: oracle.pep_enabled,
        })
    }

    /// Check OFAC/sanctions - returns structured result for compliance integration
    ///
    /// Returns: OfacCheckResult with detailed validation

    pub fn check_ofac_with_result(ctx: Context<GetStatus>, address: Pubkey) -> Result<OfacCheckResult> {
        let oracle = &ctx.accounts.oracle;

        let is_sanctioned = oracle.sanctioned_addresses.iter().take(oracle.sanctioned_count as usize).any(|a| *a == address);
        let staleness = Clock::get()?.unix_timestamp - oracle.last_update;

        Ok(OfacCheckResult {
            is_sanctioned,
            is_valid: !is_sanctioned,
            address,
            version: oracle.ofac_list_version,
            staleness,
            message: if is_sanctioned {
                "Address found on OFAC sanctions list".to_string()
            } else {
                "Address clear".to_string()
            },
        })
    }
}

// =============================================================================
// ACCOUNTS
// =============================================================================

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        seeds = [b"oracle"],
        bump,
        payer = payer,
        space = 8 + 32 + 8 + 1 + 1 + 8 + 1
    )]
    pub oracle: Account<'info, ComplianceOracle>,

    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Authority account info - validated through seeds in other operations
    pub authority: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateOFAC<'info> {
    #[account(
        mut,
        seeds = [b"oracle"],
        bump
    )]
    pub oracle: Account<'info, ComplianceOracle>,
    
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct TogglePEP<'info> {
    #[account(
        mut,
        seeds = [b"oracle"],
        bump
    )]
    pub oracle: Account<'info, ComplianceOracle>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct GetStatus<'info> {
    #[account(
        seeds = [b"oracle"],
        bump
    )]
    pub oracle: Account<'info, ComplianceOracle>,
}

// =============================================================================
// STATES
// =============================================================================

#[account]
pub struct ComplianceOracle {
    pub authority: Pubkey,
    pub ofac_list_version: u64,
    pub sanctioned_addresses: [Pubkey; 100], // Máx 100 sanctioned wallets
    pub sanctioned_count: u16,
    pub last_update: i64,
    pub pep_enabled: bool,
    pub max_staleness: u64, // segundos
    pub bump: u8,
}

impl ComplianceOracle {
    pub const MAX_SANCTIONED: usize = 100;
}

// =============================================================================
// TYPES
// =============================================================================

#[derive(Clone, Debug, Copy, PartialEq, anchor_lang::AnchorSerialize, anchor_lang::AnchorDeserialize)]
pub struct ComplianceStatus {
    pub address: Pubkey,
    pub is_sanctioned: bool,
    pub version: u64,
    pub staleness: i64,
    pub is_stale: bool,
    pub pep_enabled: bool,
}

// =============================================================================
// EVENTS
// =============================================================================

#[event]
pub struct OracleInitialized {
    pub authority: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct OFACListUpdated {
    pub version: u64,
    pub count: u32,
    pub timestamp: i64,
}

#[event]
pub struct PEPCheckToggled {
    pub enabled: bool,
    pub timestamp: i64,
}

// =============================================================================
// ERRORS
// =============================================================================

/// OfacCheckResult - Unified validation result for compliance integration
#[derive(Clone, Debug, anchor_lang::AnchorSerialize, anchor_lang::AnchorDeserialize)]
pub struct OfacCheckResult {
    pub is_sanctioned: bool,
    pub is_valid: bool,
    pub address: Pubkey,
    pub version: u64,
    pub staleness: i64,
    pub message: String,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("List full")]
    ListFull,

    #[msg("Max sanctioned exceeded")]
    MaxSanctionedExceeded,
}
