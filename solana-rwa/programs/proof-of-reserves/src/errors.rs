//! Proof of Reserves - Error Codes

use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    /// 7000 - Unauthorized access
    #[msg("Unauthorized: Not the authority")]
    Unauthorized,

    /// 7001 - Quorum not reached
    #[msg("Quorum not reached: need {} more attestations")]
    QuorumNotReached,

    /// 7002 - Attestation stale
    #[msg("Attestation is stale: older than 30 days")]
    AttestationStale,

    /// 7003 - Already approved
    #[msg("Attestation already approved")]
    AttestationIsApproved,

    /// 7004 - Invalid proof
    #[msg("Invalid Merkle proof")]
    InvalidProof,

    /// 7005 - Empty proof
    #[msg("Empty Merkle proof provided")]
    EmptyProof,

    /// 7006 - Health deficit
    #[msg("Health ratio below threshold")]
    HealthDeficit,

    /// 7007 - Duplicate attestation
    #[msg("Duplicate attestation ID")]
    DuplicateAttestation,

    /// 7008 - Invalid attester
    #[msg("Invalid attester signature")]
    InvalidAttester,

    /// 7009 - Invalid health ratio
    #[msg("Health ratio calculation error")]
    InvalidHealthRatio,

    /// 7010 - Quorum requirement exceeded
    #[msg("Quorum requirement too high")]
    QuorumTooHigh,
}
