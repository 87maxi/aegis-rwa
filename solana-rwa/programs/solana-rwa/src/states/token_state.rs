use anchor_lang::prelude::*;

#[account(zero_copy)]
#[repr(C)]
pub struct TokenState {
    pub owner: Pubkey,
    pub freeze_authority: Pubkey,
    pub total_supply: u64,
    pub name: [u8; 32],
    pub symbol: [u8; 8],
    pub token_id: [u8; 16],
    pub decimals: u8,
    pub bump: u8,
    pub _padding: [u8; 6],
}
