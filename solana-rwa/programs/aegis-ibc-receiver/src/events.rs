//! Aegis IBC Receiver - Events

use anchor_lang::prelude::*;

/// Emitted when merkle root is received from cross-chain
#[event]
pub struct MerkleRootReceived {
    /// New merkle root
    pub new_root: [u8; 32],
    /// Packet nonce
    pub nonce: u64,
    /// Relayer authority
    pub relayer: Pubkey,
    /// Timestamp
    pub timestamp: i64,
    /// Source chain
    pub source_chain: String,
}

/// Emitted when compliance response is received
#[event]
pub struct ComplianceResponseReceived {
    /// Query ID
    pub query_id: String,
    /// Is valid
    pub is_valid: bool,
    /// Relayer authority
    pub relayer: Pubkey,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when reserve attestation is received
#[event]
pub struct ReserveAttestationReceived {
    /// Attestation ID
    pub attestation_id: String,
    /// Timestamp
    pub timestamp: i64,
    /// Relayer authority
    pub relayer: Pubkey,
}

/// Emitted when relayer authority is updated
#[event]
pub struct RelayerAuthorityUpdated {
    /// New relayer authority
    pub new_authority: Pubkey,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when config is initialized
#[event]
pub struct IBCReceiverInitialized {
    /// Authority
    pub authority: Pubkey,
    /// Relayer authority
    pub relayer: Pubkey,
    /// Timestamp
    pub timestamp: i64,
}
