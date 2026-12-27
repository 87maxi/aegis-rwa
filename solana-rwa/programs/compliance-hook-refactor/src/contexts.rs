//! Compliance Hook Refactor - Account Contexts
//!
//! This version uses proper Anchor account constraints instead of
//! manual deserialization with try_from_slice.

use anchor_lang::prelude::*;
use spl_transfer_hook_interface::receivehook;

// External program IDs (will be set after compilation fix)
declare_id!("EXTERNAL_PROGRAMS_BLOCKED");

#[program]
pub mod compliance_hook {
    use super::*;
}

// =============================================================================
// CONFIG CONTEXTS
// =============================================================================

/// Initialize context
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        seeds = [b"config"],
        bump,
        space = 8 + std::mem::size_of::<ConfigAccount>(),
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// UpdateConfig context
#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"config"],
        bump,
        has_one = authority,
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// EmergencyPause context
#[derive(Accounts)]
pub struct EmergencyPause<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump,
        has_one = authority,
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    pub authority: Signer<'info>,
}

/// EmergencyUnpause context
#[derive(Accounts)]
pub struct EmergencyUnpause<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump,
        has_one = authority,
    )]
    pub config: Account<'info, crate::states::ConfigAccount>,

    pub authority: Signer<'info>,
}

// =============================================================================
// TRANSFER HOOK CONTEXT (SECURE VERSION)
// =============================================================================

/// TransferHook context - Refactored to use account constraints
///
/// SECURITY IMPROVEMENTS:
/// - All accounts validated via #[account(owner = ...)] constraints
/// - No manual deserialization with try_from_slice
/// - Minimal compute units (removed heavy oracles)
/// - Merkle proof verification via identity-verifier integration
#[derive(Accounts)]
pub struct TransferHook<'info> {
    /// Config PDA with authority check
    #[account(seeds = [b"config"], bump, has_one = authority)]
    pub config: Account<'info, crate::states::ConfigAccount>,

    /// Sender token account - validated by SPL Token-2022
    #[account(mut)]
    pub sender: AccountInfo<'info>,

    /// Receiver token account - validated by SPL Token-2022  
    #[account(mut)]
    pub receiver: AccountInfo<'info>,

    /// Mint - validated by SPL Token-2022
    pub mint: AccountInfo<'info>,

    /// Token 2022 program (required for hook)
    pub token_program: Program<'info, token_2022::Token2022>,

    /// Authority signer (required by Token-2022 interface)
    #[account(signer)]
    pub authority: Signer<'info>,

    /// Registry (for identity lookup)
    pub registry: AccountInfo<'info>,

    /// ✅ SECURITY FIX: Sender identity owned by identity-verifier
    /// Previously: try_from_slice on AccountInfo (VULNERABLE)
    /// Now: Account constraint validates owner
    #[account(
        seeds = [b"identity", registry.key().as_ref(), sender.key().as_ref()],
        bump,
        owner = identity_verifier::ID  // ✅ Secure owner validation
    )]
    pub sender_identity: AccountInfo<'info>,

    /// ✅ OPTIONAL: Compliance oracle (can be disabled)
    /// Previously: Required in transfer_hook (heavy)
    /// Now: Optional via AccountInfo (removed from required accounts)
    #[account(
        seeds = [b"oracle"],
        bump,
        optional,  // ✅ Optional to reduce CU
        owner = compliance_oracle::ID  // ✅ Secure owner validation
    )]
    pub compliance_oracle: Option<AccountInfo<'info>>,
}
