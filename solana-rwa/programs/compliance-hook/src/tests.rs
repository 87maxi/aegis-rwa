// =============================================================================
// COMPLIANCE HOOK - Unit Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use crate::{ConfigAccount, ComplianceCheckResult};
    use crate::states::{PriceFeedStatus, AttestationStatus};
    use anchor_lang::prelude::Pubkey;

    #[test]
    fn test_config_account_new() {
        let authority = Pubkey::new_unique();
        let bump = 255u8;
        let config = ConfigAccount::new(authority, bump);
        
        assert_eq!(config.authority, authority);
        assert_eq!(config.bump, bump);
        assert!(!config.paused);
        assert!(config.kyc_required);
        assert!(config.ofac_check);
        assert_eq!(config.max_transfer_amount, Some(1_000_000_000_000u64));
    }

    #[test]
    fn test_config_is_transfer_allowed() {
        let authority = Pubkey::new_unique();
        let bump = 255u8;
        let mut config = ConfigAccount::new(authority, bump);
        
        // Default: transfer allowed
        assert!(config.is_transfer_allowed());
        
        // After pause: transfer not allowed
        config.paused = true;
        assert!(!config.is_transfer_allowed());
    }

    #[test]
    fn test_config_transfer_exceeds_limit() {
        let authority = Pubkey::new_unique();
        let bump = 255u8;
        let mut config = ConfigAccount::new(authority, bump);
        
        // Default limit: 1,000,000 tokens
        assert!(!config.transfer_exceeds_limit(500_000_000_000u64)); // 500K tokens
        assert!(config.transfer_exceeds_limit(1_500_000_000_000u64)); // 1.5M tokens
        
        // Unlimted (None): never exceeds
        config.max_transfer_amount = None;
        assert!(!config.transfer_exceeds_limit(u64::MAX));
    }

    #[test]
    fn test_config_validate_price_config() {
        let authority = Pubkey::new_unique();
        let bump = 255u8;
        let mut config = ConfigAccount::new(authority, bump);
        
        // Without price feed: invalid
        assert!(!config.validate_price_config());
        
        // With price feed: valid
        let feed_id = Pubkey::new_unique();
        config.price_feed_id = Some(feed_id);
        config.price_staleness_limit = 60;
        config.price_confidence_limit = 5;
        assert!(config.validate_price_config());
    }

    #[test]
    fn test_config_validate_attestation_config() {
        let authority = Pubkey::new_unique();
        let bump = 255u8;
        let mut config = ConfigAccount::new(authority, bump);
        
        // Without attestation: invalid
        assert!(!config.validate_attestation_config());
        
        // With attestation: valid
        let attestation_pda = Pubkey::new_unique();
        config.attestation_pda = Some(attestation_pda);
        config.attestation_staleness_limit = 86400;
        config.min_quorum = 3;
        assert!(config.validate_attestation_config());
    }

    #[test]
    fn test_config_get_block_reason() {
        let authority = Pubkey::new_unique();
        let bump = 255u8;
        let config = ConfigAccount::new(authority, bump);
        
        assert!(config.get_block_reason(ComplianceCheckResult::Allowed).contains("allowed"));
        assert!(config.get_block_reason(ComplianceCheckResult::BlockedPaused).contains("blocked"));
    }

    #[test]
    fn test_compliance_check_result_enum() {
        // Test all enum variants
        let _allowed = ComplianceCheckResult::Allowed;
        let _blocked_no_kyc = ComplianceCheckResult::BlockedNoKyc;
        let _blocked_aml = ComplianceCheckResult::BlockedAmlCheck;
        let _blocked_sanctioned = ComplianceCheckResult::BlockedSanctioned;
        let _blocked_stale = ComplianceCheckResult::BlockedStalePrice;
        let _blocked_low_conf = ComplianceCheckResult::BlockedLowConfidence;
        let _blocked_insufficient = ComplianceCheckResult::BlockedInsufficientReserves;
        let _blocked_expired = ComplianceCheckResult::BlockedAttestationExpired;
        let _blocked_paused = ComplianceCheckResult::BlockedPaused;
    }

    #[test]
    fn test_price_feed_status_enum() {
        let _healthy = PriceFeedStatus::Healthy;
        let _stale = PriceFeedStatus::Stale;
        let _low_conf = PriceFeedStatus::LowConfidence;
        let _not_found = PriceFeedStatus::NotFound;
    }

    #[test]
    fn test_attestation_status_enum() {
        let _valid = AttestationStatus::Valid;
        let _no_quorum = AttestationStatus::NoQuorum;
        let _stale = AttestationStatus::Stale;
        let _not_found = AttestationStatus::NotFound;
    }
}
