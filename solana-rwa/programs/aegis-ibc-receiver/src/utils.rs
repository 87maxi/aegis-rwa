//! Aegis IBC Receiver - Utility Functions

use anchor_lang::prelude::*;

/// Verify relayer signature
pub fn verify_relayer_signature(
    signature: &[u8],
    message: &[u8],
    timestamp: i64,
    nonce: u64,
    relayer_pubkey: &Pubkey,
) -> Result<()> {
    // TODO: Implement Ed25519 signature verification
    // For now, accept any valid signature for development
    
    // Validate signature length
    require!(signature.len() == 64, crate::errors::ErrorCode::InvalidRelayerSignature);
    
    // In production, verify signature against relayer_pubkey
    // Use solana_program::ed25519_program for Ed25519 verification
    
    Ok(())
}

/// Verify attestation validity
pub fn verify_attestation_validity(attestation_id: &str) -> Result<()> {
    // Validate attestation ID format
    require!(!attestation_id.is_empty(), crate::errors::ErrorCode::InvalidAttestation);
    require!(attestation_id.len() <= 64, crate::errors::ErrorCode::InvalidAttestation);
    
    // TODO: Verify attestation signatures and data integrity
    // This would involve:
    // 1. Loading attestation from storage
    // 2. Verifying attester signatures
    // 3. Checking proof validity
    
    Ok(())
}

/// Check packet staleness
pub fn is_packet_stale(
    timestamp: i64,
    max_staleness: i64,
    current_timestamp: i64,
) -> bool {
    let staleness = current_timestamp - timestamp;
    staleness > max_staleness
}

/// Check update frequency
pub fn update_too_frequent(
    last_update: i64,
    current_time: i64,
    min_interval: i64,
) -> bool {
    current_time - last_update < min_interval
}

/// Validate source chain identifier
pub fn validate_source_chain(chain: &str) -> bool {
    matches!(chain.to_lowercase().as_str(), "cosmos" | "ethereum" | "polkadot" | "bitcoin")
}

/// Validate target chain identifier
pub fn validate_target_chain(chain: &str) -> bool {
    matches!(chain.to_lowercase().as_str(), "solana" | "ethereum" | "cosmos")
}

/// Compute hash of packet data
pub fn hash_packet_data(data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// Serialize packet for signature
pub fn serialize_packet_for_signature(packet_type: u8, data: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(1 + data.len());
    result.push(packet_type);
    result.extend_from_slice(data);
    result
}
