//! Aegis IBC Receiver - States

use anchor_lang::prelude::*;

#[account]
pub struct State {
    /// Last packet nonce (replay protection)
    pub last_packet_nonce: u64,
    /// Last merkle root received
    pub last_merkle_root: [u8; 32],
    /// Last merkle root update timestamp
    pub last_merkle_update: i64,
    /// Last reserve attestation ID
    pub last_attestation_id: String,
    /// Last attestation timestamp
    pub last_attestation_time: i64,
    /// Pending queries map
    pub pending_queries: std::collections::HashMap<String, QueryStatus>,
    /// Bump seed
    pub bump: u8,
}

#[derive(Clone, Debug, AnchorSerialize, AnchorDeserialize, Default)]
pub struct QueryStatus {
    pub is_valid: bool,
    pub reason: String,
    pub timestamp: i64,
    pub resolved: bool,
}

impl State {
    pub fn new(bump: u8) -> Self {
        Self {
            last_packet_nonce: 0,
            last_merkle_root: [0u8; 32],
            last_merkle_update: 0,
            last_attestation_id: String::new(),
            last_attestation_time: 0,
            pending_queries: std::collections::HashMap::new(),
            bump,
        }
    }
}

/// Config account for IBC receiver
#[account]
pub struct Config {
    /// Authority for updates
    pub authority: Pubkey,
    /// Active state (if any)
    pub state: Option<Pubkey>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            authority: Pubkey::default(),
            state: None,
        }
    }
}
