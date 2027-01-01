// =============================================================================
// COMPLIANCE ORACLE - Events
// =============================================================================

use anchor_lang::prelude::*;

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
