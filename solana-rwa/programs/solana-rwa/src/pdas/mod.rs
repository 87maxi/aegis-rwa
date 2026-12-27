use anchor_lang::prelude::*;

// TOKEN MIGRATION NOTE: derive_balance_pda removed
// BalanceAccount eliminated in Phase 0 - migrated to native SPL Token-2022 accounts

/// Derive the PDA for a FrozenAccount
pub fn derive_frozen_pda(token: &Pubkey, wallet: &Pubkey) -> (Pubkey, u8) {
    let seeds = &[b"frozen", token.as_ref(), wallet.as_ref()];
    Pubkey::find_program_address(seeds, &crate::id())
}

/// Derive the PDA for an AgentAccount
pub fn derive_agent_pda(token: &Pubkey, agent: &Pubkey) -> (Pubkey, u8) {
    let seeds = &[b"agent", token.as_ref(), agent.as_ref()];
    Pubkey::find_program_address(seeds, &crate::id())
}

/// Derive the PDA for TokenState
/// Seeds: [b"token", owner] - simplified for TXTX PDA derivation compatibility
/// NOTE: TokenState also being eliminated in Phase 0 - this is legacy
pub fn derive_token_state_pda(owner: &Pubkey) -> (Pubkey, u8) {
    let seeds = &[b"token", owner.as_ref()];
    Pubkey::find_program_address(seeds, &crate::id())
}
