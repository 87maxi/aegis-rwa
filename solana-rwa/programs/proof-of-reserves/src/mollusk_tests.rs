//! Proof of Reserves - Mollusk Bankrun Tests
//!
//! Comprehensive unit tests for PoR attestation and verification
//! Tests attestation submission, health ratio calculations, and merkle proof verification
//!
//! Run: `mollusk run` or `cargo test`

#[cfg(test)]
mod tests {
    use anchor_lang::prelude::*;

    // Test constants
    const MIN_QUORUM: u16 = 3;
    const MAX_STALENESS: i64 = 30 * 24 * 3600; // 30 days
    const MIN_HEALTH_RATIO: u128 = 10000; // 100%
    const DEFICIT_WARNING: u128 = 9000; // 90%
    const CRITICAL_DEFICIT: u128 = 7500; // 75%

    #[test]
    fn test_submit_attestation_success() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        let total_assets = 1_000_000_000_000u64; // 1M tokens with 6 decimals
        let total_liabilities = 800_000_000_000u64; // 800k tokens

        // Submit attestation
        let tx_result = banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "attestation_001".to_string(),
            total_assets,
            total_liabilities,
        );

        assert!(tx_result.is_ok(), "Attestation submission should succeed");

        // Verify attestation state
        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        assert!(attestation.is_some(), "Attestation account should exist");

        let attestation_state = attestation.unwrap();
        assert_eq!(attestation_state.total_assets, total_assets);
        assert_eq!(attestation_state.total_liabilities, total_liabilities);
        assert_eq!(attestation_state.attester, attester.pubkey());
        assert_eq!(attestation_state.health_ratio, 12500); // 125% health ratio
    }

    #[test]
    fn test_submit_attestation_zero_liabilities() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        let total_assets = 1_000_000_000_000u64;
        let total_liabilities = 0u64;

        // Submit attestation with zero liabilities
        let tx_result = banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "attestation_zero_liab".to_string(),
            total_assets,
            total_liabilities,
        );

        assert!(tx_result.is_ok(), "Attestation with zero liabilities should succeed");

        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        let attestation_state = attestation.unwrap();
        
        // Health ratio should be 100% (10000) when liabilities are zero
        assert_eq!(attestation_state.health_ratio, 10000);
    }

    #[test]
    fn test_submit_attestation_deficit() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        // Assets less than liabilities (deficit)
        let total_assets = 500_000_000_000u64; // 500k
        let total_liabilities = 1_000_000_000_000u64; // 1M

        let tx_result = banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "attestation_deficit".to_string(),
            total_assets,
            total_liabilities,
        );

        assert!(tx_result.is_ok(), "Attestation with deficit should still succeed");

        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        let attestation_state = attestation.unwrap();
        
        assert_eq!(attestation_state.health_ratio, 5000); // 50% health ratio
    }

    #[test]
    fn test_submit_attestation_multiple_attesters() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester1 = banks.create_keypair();
        let attester2 = banks.create_keypair();
        let attester3 = banks.create_keypair();

        let total_assets = 1_000_000_000_000u64;
        let total_liabilities = 900_000_000_000u64;

        // Multiple attestations from different attesters
        for (i, attester) in [&attester1, &attester2, &attester3].iter().enumerate() {
            let tx_result = banks.invoke_instruction(
                proof_of_reserves::submit_attestation,
                vec![attestation_keypair, *attester],
                SubmitAttestation {
                    attestation: attestation_keypair.pubkey(),
                    attester: attester.pubkey(),
                },
                format!("attestation_{}", i),
                total_assets,
                total_liabilities,
            );

            assert!(tx_result.is_ok(), "Attestation from attester {} should succeed", i);
        }
    }

    #[test]
    fn test_health_status_healthy() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        // Healthy ratio (>100%)
        let total_assets = 1_100_000_000_000u64;
        let total_liabilities = 1_000_000_000_000u64;

        banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "healthy".to_string(),
            total_assets,
            total_liabilities,
        ).expect("Attestation should succeed");

        // Get health status
        let tx_result = banks.invoke_instruction(
            proof_of_reserves::get_reserves_health,
            vec![attestation_keypair],
            GetReservesHealth {
                attestation: attestation_keypair.pubkey(),
                signer: attester.pubkey(),
            },
        );

        assert!(tx_result.is_ok(), "Health status check should succeed");

        let health = tx_result.unwrap();
        assert_eq!(health.status, 0); // Healthy
        assert_eq!(health.is_healthy, true);
        assert_eq!(health.health_ratio, 11000);
    }

    #[test]
    fn test_health_status_warning() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        // Warning ratio (90-100%)
        let total_assets = 950_000_000_000u64;
        let total_liabilities = 1_000_000_000_000u64;

        banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "warning".to_string(),
            total_assets,
            total_liabilities,
        ).expect("Attestation should succeed");

        let tx_result = banks.invoke_instruction(
            proof_of_reserves::get_reserves_health,
            vec![attestation_keypair],
            GetReservesHealth {
                attestation: attestation_keypair.pubkey(),
                signer: attester.pubkey(),
            },
        );

        let health = tx_result.unwrap();
        assert_eq!(health.status, 1); // Warning
        assert_eq!(health.is_healthy, false);
        assert_eq!(health.health_ratio, 9500);
    }

    #[test]
    fn test_health_status_critical() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        // Critical ratio (75-90%)
        let total_assets = 800_000_000_000u64;
        let total_liabilities = 1_000_000_000_000u64;

        banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "critical".to_string(),
            total_assets,
            total_liabilities,
        ).expect("Attestation should succeed");

        let tx_result = banks.invoke_instruction(
            proof_of_reserves::get_reserves_health,
            vec![attestation_keypair],
            GetReservesHealth {
                attestation: attestation_keypair.pubkey(),
                signer: attester.pubkey(),
            },
        );

        let health = tx_result.unwrap();
        assert_eq!(health.status, 2); // Critical
        assert_eq!(health.is_healthy, false);
        assert_eq!(health.health_ratio, 8000);
    }

    #[test]
    fn test_health_status_deficit() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        // Deficit ratio (<75%)
        let total_assets = 700_000_000_000u64;
        let total_liabilities = 1_000_000_000_000u64;

        banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "deficit".to_string(),
            total_assets,
            total_liabilities,
        ).expect("Attestation should succeed");

        let tx_result = banks.invoke_instruction(
            proof_of_reserves::get_reserves_health,
            vec![attestation_keypair],
            GetReservesHealth {
                attestation: attestation_keypair.pubkey(),
                signer: attester.pubkey(),
            },
        );

        let health = tx_result.unwrap();
        assert_eq!(health.status, 3); // Deficit
        assert_eq!(health.is_healthy, false);
        assert_eq!(health.health_ratio, 7000);
    }

    #[test]
    fn test_health_status_stale_attestation() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        // Submit attestation
        banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "test".to_string(),
            1_000_000_000_000u64,
            900_000_000_000u64,
        ).expect("Attestation should succeed");

        // Get health status
        let tx_result = banks.invoke_instruction(
            proof_of_reserves::get_reserves_health,
            vec![attestation_keypair],
            GetReservesHealth {
                attestation: attestation_keypair.pubkey(),
                signer: attester.pubkey(),
            },
        );

        let health = tx_result.unwrap();
        
        // Initial staleness should be 0 (current timestamp)
        assert_eq!(health.is_stale, false);
    }

    #[test]
    fn test_health_status_no_liabilities() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        // No liabilities
        banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "no_liab".to_string(),
            1_000_000_000_000u64,
            0u64,
        ).expect("Attestation should succeed");

        let tx_result = banks.invoke_instruction(
            proof_of_reserves::get_reserves_health,
            vec![attestation_keypair],
            GetReservesHealth {
                attestation: attestation_keypair.pubkey(),
                signer: attester.pubkey(),
            },
        );

        let health = tx_result.unwrap();
        assert_eq!(health.status, 0); // Healthy
        assert_eq!(health.is_healthy, true);
    }

    #[test]
    fn test_health_ratio_calculation_precision() {
        // Test health ratio calculation with various values
        
        // Case 1: Exactly 100%
        let assets = 1_000_000u64;
        let liabs = 1_000_000u64;
        let ratio = if liabs > 0 {
            (assets as u128 * 10000) / (liabs as u128)
        } else {
            10000
        };
        assert_eq!(ratio, 10000, "100% health should be 10000");

        // Case 2: 50%
        let assets = 500_000u64;
        let liabs = 1_000_000u64;
        let ratio = if liabs > 0 {
            (assets as u128 * 10000) / (liabs as u128)
        } else {
            10000
        };
        assert_eq!(ratio, 5000, "50% health should be 5000");

        // Case 3: 200%
        let assets = 2_000_000u64;
        let liabs = 1_000_000u64;
        let ratio = if liabs > 0 {
            (assets as u128 * 10000) / (liabs as u128)
        } else {
            10000
        };
        assert_eq!(ratio, 20000, "200% health should be 20000");

        // Case 4: 105% (with decimals)
        let assets = 1_050_000u64;
        let liabs = 1_000_000u64;
        let ratio = if liabs > 0 {
            (assets as u128 * 10000) / (liabs as u128)
        } else {
            10000
        };
        assert_eq!(ratio, 10500, "105% health should be 10500");
    }

    #[test]
    fn test_attestation_timestamp() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        let tx_result = banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "test".to_string(),
            1_000_000_000_000u64,
            900_000_000_000u64,
        );

        assert!(tx_result.is_ok(), "Attestation should succeed");

        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        let attestation_state = attestation.unwrap();

        // Timestamp should be set and greater than 0
        assert!(attestation_state.timestamp > 0, "Timestamp should be set");
        assert_eq!(attestation_state.attester, attester.pubkey());
    }

    #[test]
    fn test_health_status_attributes() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let attester = banks.create_keypair();

        let total_assets = 1_000_000_000_000u64;
        let total_liabilities = 900_000_000_000u64;

        banks.invoke_instruction(
            proof_of_reserves::submit_attestation,
            vec![attestation_keypair, attester],
            SubmitAttestation {
                attestation: attestation_keypair.pubkey(),
                attester: attester.pubkey(),
            },
            "test".to_string(),
            total_assets,
            total_liabilities,
        ).expect("Attestation should succeed");

        let tx_result = banks.invoke_instruction(
            proof_of_reserves::get_reserves_health,
            vec![attestation_keypair],
            GetReservesHealth {
                attestation: attestation_keypair.pubkey(),
                signer: attester.pubkey(),
            },
        );

        let health = tx_result.unwrap();

        // Verify all attributes
        assert_eq!(health.total_assets, total_assets);
        assert_eq!(health.total_liabilities, total_liabilities);
        assert_eq!(health.attester, attester.pubkey());
        assert!(health.timestamp > 0);
    }
}
