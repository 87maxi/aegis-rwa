// =============================================================================
// CREDENTIAL ISSUER - Unit Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use crate::{CredentialType, CredentialStatus, Credential, KYC_BYTES, AML_BYTES, BOTH_BYTES, ACTIVE_BYTES, SUSPENDED_BYTES, REVOKED_BYTES, DEFAULT_EXPIRY_SECONDS, AML_DEFAULT_EXPIRY_SECONDS, MAX_CREDENTIAL_TYPE_LEN, MAX_CREDENTIAL_STATUS_LEN, MAX_ALGORITHM_VERSION_LEN, MAX_METADATA_LEN};

    #[test]
    fn test_credential_type_enum() {
        let kyc = CredentialType::Kyc;
        let aml = CredentialType::Aml;
        let both = CredentialType::Both;
        let _custom = CredentialType::Custom(1);
        
        // Test as_str
        assert_eq!(kyc.as_str(), "kyc");
        assert_eq!(aml.as_str(), "aml");
        assert_eq!(both.as_str(), "both");
        
        // Test to_bytes
        assert_eq!(kyc.to_bytes(), KYC_BYTES);
        assert_eq!(aml.to_bytes(), AML_BYTES);
        assert_eq!(both.to_bytes(), BOTH_BYTES);
        
        // Test from_bytes
        assert_eq!(CredentialType::from_bytes(&KYC_BYTES), Some(CredentialType::Kyc));
        assert_eq!(CredentialType::from_bytes(&AML_BYTES), Some(CredentialType::Aml));
        assert_eq!(CredentialType::from_bytes(&BOTH_BYTES), Some(CredentialType::Both));
        assert_eq!(CredentialType::from_bytes(&[0u8; 16]), None);
    }

    #[test]
    fn test_credential_status_enum() {
        let active = CredentialStatus::Active;
        let suspended = CredentialStatus::Suspended;
        let revoked = CredentialStatus::Revoked;
        
        // Test as_str
        assert_eq!(active.as_str(), "active");
        assert_eq!(suspended.as_str(), "suspended");
        assert_eq!(revoked.as_str(), "revoked");
        
        // Test allows_transfers
        assert!(active.allows_transfers());
        assert!(!suspended.allows_transfers());
        assert!(!revoked.allows_transfers());
        
        // Test to_bytes
        assert_eq!(active.to_bytes(), ACTIVE_BYTES);
        assert_eq!(suspended.to_bytes(), SUSPENDED_BYTES);
        assert_eq!(revoked.to_bytes(), REVOKED_BYTES);
        
        // Test from_bytes
        assert_eq!(CredentialStatus::from_bytes(&ACTIVE_BYTES), Some(CredentialStatus::Active));
        assert_eq!(CredentialStatus::from_bytes(&SUSPENDED_BYTES), Some(CredentialStatus::Suspended));
        assert_eq!(CredentialStatus::from_bytes(&REVOKED_BYTES), Some(CredentialStatus::Revoked));
        assert_eq!(CredentialStatus::from_bytes(&[0u8; 16]), None);
    }

    #[test]
    fn test_credential_status_bytes_constants() {
        // Verify constants are correctly sized
        assert_eq!(KYC_BYTES.len(), MAX_CREDENTIAL_TYPE_LEN);
        assert_eq!(AML_BYTES.len(), MAX_CREDENTIAL_TYPE_LEN);
        assert_eq!(BOTH_BYTES.len(), MAX_CREDENTIAL_TYPE_LEN);
        assert_eq!(ACTIVE_BYTES.len(), MAX_CREDENTIAL_STATUS_LEN);
        assert_eq!(SUSPENDED_BYTES.len(), MAX_CREDENTIAL_STATUS_LEN);
        assert_eq!(REVOKED_BYTES.len(), MAX_CREDENTIAL_STATUS_LEN);
    }

    #[test]
    fn test_credential_compute_hash() {
        let user_did: [u8; 64] = [0u8; 64];
        let credential_type = CredentialType::Kyc;
        let timestamp = 1000i64;
        
        let hash = Credential::compute_hash(&user_did, credential_type.clone(), timestamp);
        
        // Hash should be 32 bytes
        assert_eq!(hash.len(), 32);
        
        // Same inputs should produce same hash
        let hash2 = Credential::compute_hash(&user_did, credential_type.clone(), timestamp);
        assert_eq!(hash, hash2);
        
        // Different timestamps should produce different hash
        let hash3 = Credential::compute_hash(&user_did, credential_type, 2000i64);
        assert_ne!(hash, hash3);
    }

    #[test]
    fn test_credential_type_comparison() {
        let kyc = CredentialType::Kyc;
        let aml = CredentialType::Aml;
        
        assert_eq!(kyc, CredentialType::Kyc);
        assert_eq!(kyc, kyc);
        assert_ne!(kyc, aml);
    }

    #[test]
    fn test_default_expiry_constants() {
        assert_eq!(DEFAULT_EXPIRY_SECONDS, 365 * 24 * 3600); // 1 year in seconds
        assert_eq!(AML_DEFAULT_EXPIRY_SECONDS, 2 * 365 * 24 * 3600); // 2 years in seconds
    }

    #[test]
    fn test_max_lengths_constants() {
        assert_eq!(MAX_CREDENTIAL_TYPE_LEN, 16);
        assert_eq!(MAX_ALGORITHM_VERSION_LEN, 32);
        assert_eq!(MAX_METADATA_LEN, 128);
        assert_eq!(MAX_CREDENTIAL_STATUS_LEN, 16);
    }
}
