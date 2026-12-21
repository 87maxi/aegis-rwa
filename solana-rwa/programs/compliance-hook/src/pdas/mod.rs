// =============================================================================
// pdas - PDA derivation helpers
// =============================================================================

use anchor_lang::prelude::*;

/// Derive the ConfigAccount PDA
/// 
/// Usage:
///   let (config_pda, _) = ConfigAccount::derive_pda()?;
/// 
/// Seeds: [b"config"]
pub fn derive_config_pda() -> (Pubkey, u8) {
    let seeds = &[b"config"];
    let (pda, bump) = Pubkey::find_program_address(seeds, &crate::id());
    (pda, bump)
}

/// Load the ConfigAccount from on-chain storage
pub fn load_config(ctx: &Context<Initialize>) -> Result<Account<ConfigAccount>> {
    Ok(ctx.accounts.config.clone())
}
