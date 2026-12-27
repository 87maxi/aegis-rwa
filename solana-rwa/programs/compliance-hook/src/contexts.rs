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
// 2. remaining_accounts:
//    - Accounts passed to CPI instructions
//    - Stored in Context.remaining_accounts
//    - Used for cross-program invocations
//
// 3. Bump Verification:
//    - Always verify bumps explicitly for security
//    - Prevents account injection attacks
// =============================================================================

use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use extra_accounts::ExtraAccountMetaList;
use spl_transfer_hook_interface::receivehook;

// Import states module types
use crate::states::ConfigAccount;

// =============================================================================
// INITIALIZE CONTEXT
// =============================================================================

/// Context for initialize instruction
#[derive(Accounts)]
#[instruction(bump: u8)]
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
#[instruction(bump: u8)]
pub struct UpdateConfig<'info> {
    /// Payer for rent
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Config PDA to update with bump AND authority verification
    /// 🔴 SEC-002 FIX: has_one=authority constraint prevents unauthorized config changes
    #[account(
        mut,
        seeds = [b"config"],
        bump = bump,
        has_one = authority  // ✅ Authority must match config.authority
    )]
    pub config: Account<'info, ConfigAccount>,

    /// Authority who updates (must sign and match config)
    pub authority: Signer<'info>,

    /// System program for rent payment
    pub system_program: Program<'info, System>,
}

// =============================================================================
// EMERGENCY_PAUSE CONTEXT
// =============================================================================

/// Context for emergency_pause instruction
#[derive(Accounts)]
#[instruction(bump: u8)]
pub struct EmergencyPause<'info> {
    /// Config PDA with explicit bump verification
    #[account(
        mut,
        seeds = [b"config"],
        bump = bump,
    )]
    pub config: Account<'info, ConfigAccount>,

    /// Authority who pauses (must sign)
    pub authority: Signer<'info>,
}

// =============================================================================
// EMERGENCY_UNPAUSE CONTEXT
// =============================================================================

/// Context for emergency_unpause instruction
#[derive(Accounts)]
#[instruction(bump: u8)]
pub struct EmergencyUnpause<'info> {
    /// Config PDA with explicit bump verification
    #[account(
        mut,
        seeds = [b"config"],
        bump = bump,
    )]
    pub config: Account<'info, ConfigAccount>,

    /// Authority who unpauses (must sign)
    pub authority: Signer<'info>,
}

// =============================================================================
// TRANSFER_HOOK CONTEXT
// =============================================================================

/// Context for TransferHook instruction (Token-2022 callback)
///
/// 🔴 SEC-003 FIX: Implements correct Token-2022 TransferHook interface
/// - #[interface(spl_transfer_hook_interface::execute)] for Token-2022 recognition
/// - ExtraAccountMetaList for handling extra accounts from Token-2022
/// - Authority signer required for hook execution
///
/// 🔴 SEC-001 FIX: Includes oracle accounts for real validation CPI calls
/// - identity-registry: KYC verification via CheckIdentity
/// - compliance-oracle: OFAC/sanctions check via check_ofac_with_result
/// - pyth-mock: Price validation via validate_price_feed_with_limits
/// - reserve-oracle: Attestation validation via validate_attestation
#[interface(spl_transfer_hook_interface::execute)]
pub struct TransferHook<'info> {
    /// Config PDA with bump verification
    #[account(seeds = [b"config"], bump)]
    pub config: Account<'info, crate::states::ConfigAccount>,

    /// CHECK: Sender token account - validated by Token-2022 program
    #[account(mut)]
    pub sender: AccountInfo<'info>,

    /// CHECK: Receiver token account - validated by Token-2022 program
    #[account(mut)]
    pub receiver: AccountInfo<'info>,

    /// CHECK: Token mint - validated by Token-2022 program
    pub mint: AccountInfo<'info>,

    /// Token 2022 program (required for hook validation)
    pub token_program: Program<'info, Token2022>,

    /// Authority signer required for hook execution
    /// 🔴 SEC-003 FIX: Required by Token-2022 interface
    #[account(signer)]
    pub authority: Signer<'info>,

    /// Extra accounts from Token-2022
    /// 🔴 SEC-003 FIX: Required for passing additional context to hook
    #[account(constraint = extra_accounts.try_borrow().is_ok() && extra_accounts.try_borrow()?.len() == 0)]
    pub extra_accounts: Option<ExtraAccountMetaList<'info>>,

    // =============================================================================
    // ORACLE ACCOUNTS - SEC-001 FIX: Required for real validation CPI calls
    // =============================================================================
    //
    // KYC Verification (identity-registry):
    #[account(
        seeds = [b"registry"],
        bump
    )]
    pub registry: Account<'info, crate::oracles::IdentityRegistryState>,

    #[account(
        seeds = [b"identity", registry.key().as_ref(), sender.key().as_ref()],
        bump
    )]
    pub sender_identity: Option<AccountLoader<'info, crate::oracles::IdentityAccount>>,

    // OFAC Check (compliance-oracle):
    #[account(
        seeds = [b"oracle"],
        bump
    )]
    pub compliance_oracle: Account<'info, crate::oracles::ComplianceOracle>,

    // Price Feed (pyth-mock):
    #[account(
        seeds = [b"feed", price_feed.key().as_ref()],
        bump
    )]
    pub price_feed: Account<'info, crate::oracles::PriceFeed>,

    pub price_feed: Pubkey,

    // Reserve Attestation (reserve-oracle):
    #[account(
        seeds = [b"attestation"],
        bump
    )]
    pub attestation: Account<'info, crate::oracles::Attestation>,
}
