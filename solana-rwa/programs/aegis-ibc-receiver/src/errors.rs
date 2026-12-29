//! Aegis IBC Receiver - Error Codes

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    /// 6100 - Unauthorized access
    #[msg("Unauthorized: Not the authority")]
    Unauthorized,

    /// 6101 - Replay attack detected
    #[msg("Replay attack: nonce not greater than last")]
    ReplayAttack,

    /// 6102 - Packet too stale
    #[msg("Packet is stale: timestamp too old")]
    StalePacket,

    /// 6103 - Invalid relayer signature
    #[msg("Invalid relayer signature")]
    InvalidRelayerSignature,

    /// 6104 - Invalid attestation
    #[msg("Invalid attestation format or content")]
    InvalidAttestation,

    /// 6105 - Missing pending query
    #[msg("Pending query not found")]
    QueryNotFound,

    /// 6106 - Invalid source chain
    #[msg("Invalid source chain identifier")]
    InvalidSourceChain,

    /// 6107 - Invalid target chain
    #[msg("Invalid target chain identifier")]
    InvalidTargetChain,

    /// 6108 - Attestation verification failed
    #[msg("Attestation verification failed")]
    AttestationVerificationFailed,

    /// 6109 - Merkle root update too frequent
    #[msg("Merkle root update interval too short")]
    UpdateTooFrequent,

    /// 6110 - Invalid packet type
    #[msg("Invalid packet type")]
    InvalidPacketType,

    /// 6111 - Invalid packet data
    #[msg("Invalid packet data format")]
    InvalidPacketData,
}
