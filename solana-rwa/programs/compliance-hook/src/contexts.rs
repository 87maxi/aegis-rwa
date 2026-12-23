// =============================================================================
// COMPLIANCE HOOK - Contexts/Accounts
// =============================================================================
//
// This module defines all account contexts for compliance hook instructions.
//
// Rust Basics:
// ------------
//
// 1. #[derive(Accounts)]:
//    - Like Python dataclass for account validation
//    - Each field is an account that gets validated
//    - Anchor validates types, ownership, mutability
//
// 2. Remaining Accounts:
//    - Accounts passed to CPI instructions
//    - Stored in Context.remaining_accounts
//    - Used for cross-program invocations
//
// 3. CPI Context Pattern:
//    - CpiContext<'_, '_, '_, '_, InstructionType>
//    - 4 lifetimes: ctx, account_infos, remaining_accounts, program
//    - Contains program account + accounts for CPI
//
// 4. Context Fields Order:
//    - Signers first (must sign)
//    - Owned accounts (mut)
//    - Owned accounts (immutable)
//    - Remaining accounts (for CPI)
//    - System program
//
// 5. remaining_accounts Usage:
//    - For CPI calls to other programs
//    - Contains accounts for credential-issuer, oracles, etc.
//    - Order and types must match called program

use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;

// =============================================================================
// INITIALIZE CONTEXT
// =============================================================================

/// Context for initialize instruction
#[derive(Accounts)]
pub struct Initialize<'info> {
    /// Payer for account creation
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Config PDA to initialize
    #[account(
        init,
        payer = payer,
        seeds = [b"config"],
        bump,
        space = 8 + std::mem::size_of::<ConfigAccount>(),
    )]
    pub config: Account<'info, ConfigAccount>,

    /// Authority (admin)
    pub authority: Signer<'info>,

    /// System program
    pub system_program: Program<'info, System>,
}

// =============================================================================
// UPDATE_CONFIG CONTEXT
// =============================================================================

/// Context for update_config instruction
#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    /// Payer for rent (optional)
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Config PDA to update
    #[account(
        mut,
        seeds = [b"config"],
        bump = config.bump,
    )]
    pub config: Account<'info, ConfigAccount>,

    /// Authority who updates (must sign)
    pub authority: Signer<'info>,
}

// =============================================================================
// EMERGENCY_PAUSE CONTEXT
// =============================================================================

/// Context for emergency_pause instruction
#[derive(Accounts)]
pub struct EmergencyPause<'info> {
    /// Config PDA
    #[account(
        mut,
        seeds = [b"config"],
        bump = config.bump,
    )]
    pub config: Account<'info, ConfigAccount>,

    /// Authority (must sign)
    pub authority: Signer<'info>,
}

// =============================================================================
// UNPAUSE CONTEXT
// =============================================================================

/// Context for unpause instruction
#[derive(Accounts)]
pub struct Unpause<'info> {
    /// Config PDA
    #[account(
        mut,
        seeds = [b"config"],
        bump = config.bump,
    )]
    pub config: Account<'info, ConfigAccount>,

    /// Authority (must sign)
    pub authority: Signer<'info>,
}

// =============================================================================
// TRANSFER_HOOK CONTEXT
// =============================================================================

/// Context for transfer_hook instruction (Token-2022)
///
/// This context is used by Token-2022 to call our TransferHook callback
/// before allowing a token transfer.
///
/// remaining_accounts contains:
/// - credential-issuer accounts (if kyc_required)
/// - compliance-oracle accounts (if ofac_check)
/// - pyth-mock accounts (if price validation enabled)
/// - reserve-oracle accounts (if attestation validation enabled)

#[derive(Accounts)]
pub struct TransferHook<'info> {
    /// Config PDA (for compliance rules)
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, ConfigAccount>,

    /// Sender token account (must be mutable)
    #[account(mut)]
    pub sender: AccountInfo<'info>,

    /// Receiver token account (must be mutable)
    #[account(mut)]
    pub receiver: AccountInfo<'info>,

    /// Token mint
    pub mint: AccountInfo<'info>,

    /// Token 2022 program
    pub token_program: Program<'info, Token2022>,

    /// Associated token program
    pub associated_token_program: Program<'info, Token2022>,

    // =====================================================================
    // REMAINING ACCOUNTS (for CPI to other programs)
    // =====================================================================
    
    /// credential-issuer program (for KYC validation)
    #[account(constraint = credential_issuer_program.key() == CREDENTIAL_ISSUER_PROGRAM_ID @ ErrorCode::WrongProgramId)]
    pub credential_issuer_program: AccountInfo<'info>,

    /// compliance-oracle program (for OFAC check)
    #[account(constraint = compliance_oracle_program.key() == COMPLIANCE_ORACLE_PROGRAM_ID @ ErrorCode::WrongProgramId)]
    pub compliance_oracle_program: AccountInfo<'info>,

    /// pyth-mock program (for price validation)
    #[account(constraint = pyth_mock_program.key() == PYTH_MOCK_PROGRAM_ID @ ErrorCode::WrongProgramId)]
    pub pyth_mock_program: AccountInfo<'info>,

    /// reserve-oracle program (for attestation check)
    #[account(constraint = reserve_oracle_program.key() == RESERVE_ORACLE_PROGRAM_ID @ ErrorCode::WrongProgramId)]
    pub reserve_oracle_program: AccountInfo<'info>,

    /// System program (for error handling)
    pub system_program: Program<'info, System>,
}

// Helper function to extract remaining accounts for CPI
pub fn get_remaining_accounts_for_transfer<'info>(
    ctx: &TransferHook<'info>,
) -> Vec<&'info AccountInfo<'info>> {
    let mut remaining = Vec::new();

    // Add credential-issuer accounts if KYC required
    if ctx.config.kyc_required {
        // In production, you'd need to add credential accounts here
        // For now, this is a placeholder
    }

    // Add compliance-oracle accounts if OFAC check enabled
    if ctx.config.ofac_check {
        // Add oracle accounts
        // In production, find and add compliance-oracle accounts
    }

    // Add pyth-mock accounts if price validation enabled
    if ctx.config.price_feed_id.is_some() {
        // Add price feed accounts
        // In production, add pyth-mock price feed account
    }

    // Add reserve-oracle accounts if attestation enabled
    if ctx.config.attestation_pda.is_some() {
        // Add attestation account
        // In production, add attestation PDA account
    }

    remaining
}

// =============================================================================
// CONFIG UPDATE CONTEXT
// =============================================================================

/// Context for config update instruction
#[derive(Accounts)]
pub struct UpdateConfigComplete<'info> {
    /// Payer
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Config PDA
    #[account(
        mut,
        seeds = [b"config"],
        bump = config.bump,
    )]
    pub config: Account<'info, ConfigAccount>,

    /// Authority
    pub authority: Signer<'info>,

    /// System program (for rent if creating account)
    pub system_program: Program<'info, System>,
}

// =============================================================================
// PROGRAM ID CONSTANTS
// =============================================================================

// These should be set in Anchor.toml and imported
// For now, using placeholder values

/// credential-issuer program ID
pub const CREDENTIAL_ISSUER_PROGRAM_ID: Pubkey = 
    solana_program::pubkey!("3nK9hVpR7mW8uY5cQ2xT4bL6fJ8dA1sE9wZ7oC3vX2qG");

/// compliance-oracle program ID  
pub const COMPLIANCE_ORACLE_PROGRAM_ID: Pubkey =
    solana_program::pubkey!("DMNPpJSjtdgo9aYgL5LXtas4hocAe9zrhHW84DpzT5jY");

/// pyth-mock program ID
pub const PYTH_MOCK_PROGRAM_ID: Pubkey =
    solana_program::pubkey!("BM5LRY6A1CaaLhF2mcMoe6CELynEdEMXUdFbLT5hzwpr");

/// reserve-oracle program ID
pub const RESERVE_ORACLE_PROGRAM_ID: Pubkey =
    solana_program::pubkey!("62NRsrfE1vct8qewSViLZbbwm9B5enGMkMMJaNw6JE1R");

// =============================================================================
// MODULE EXPORTS
// =============================================================================

pub use contexts::*;
