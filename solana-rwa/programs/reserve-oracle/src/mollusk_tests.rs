//! Reserve Oracle - Mollusk Bankrun Tests
//!
//! Comprehensive unit tests for reserve oracle multi-sig attestation
//! Tests attestation initialization, signing, quorum validation, and updates
//!
//! Run: `mollusk run` or `cargo test`

#[cfg(test)]
mod tests {
    use anchor_lang::prelude::*;

    // Test constants
    const MAX_CUSTODIANS: usize = 5;
    const MIN_QUORUM: u8 = 3;
    const DEFAULT_MAX_STALENESS: i64 = 24 * 3600; // 24 hours

    #[test]
    fn test_initialize_attestation_success() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let custodians = vec![
            banks.create_keypair().pubkey(),
            banks.create_keypair().pubkey(),
            banks.create_keypair().pubkey(),
            banks.create_keypair().pubkey(),
            banks.create_keypair().pubkey(),
        ];

        let total_reserves = 1_000_000_000_000u64;
        let total_supply = 900_000_000_000u64;

        let tx_result = banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            total_reserves,
            total_supply,
            custodians.clone(),
        );

        assert!(tx_result.is_ok(), "Attestation initialization should succeed");

        // Verify attestation state
        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        assert!(attestation.is_some(), "Attestation account should exist");

        let attestation_state = attestation.unwrap();
        assert_eq!(attestation_state.total_reserves, total_reserves);
        assert_eq!(attestation_state.total_supply, total_supply);
        assert_eq!(attestation_state.custodians.len(), 5);
        assert_eq!(attestation_state.min_quorum, MIN_QUORUM);
        assert_eq!(attestation_state.quorum_reached, false);
    }

    #[test]
    fn test_initialize_attestation_insufficient_reserves() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let custodians = vec![
            banks.create_keypair().pubkey(),
            banks.create_keypair().pubkey(),
        ];

        // Reserves less than supply (insufficient backing)
        let total_reserves = 800_000_000_000u64;
        let total_supply = 900_000_000_000u64;

        let tx_result = banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            total_reserves,
            total_supply,
            custodians,
        );

        assert!(tx_result.is_err(), "Attestation with insufficient reserves should fail");
    }

    #[test]
    fn test_initialize_attestation_no_custodians() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let total_reserves = 1_000_000_000_000u64;
        let total_supply = 900_000_000_000u64;

        let tx_result = banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            total_reserves,
            total_supply,
            vec![], // No custodians
        );

        assert!(tx_result.is_err(), "Attestation with no custodians should fail");
    }

    #[test]
    fn test_initialize_attestation_too_many_custodians() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let total_reserves = 1_000_000_000_000u64;
        let total_supply = 900_000_000_000u64;

        // More than 5 custodians
        let custodians: Vec<Pubkey> = (0..6)
            .map(|_| banks.create_keypair().pubkey())
            .collect();

        let tx_result = banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            total_reserves,
            total_supply,
            custodians,
        );

        assert!(tx_result.is_err(), "Attestation with too many custodians should fail");
    }

    #[test]
    fn test_sign_attestation_success() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let custodian1 = banks.create_keypair();
        let custodian2 = banks.create_keypair();
        let custodian3 = banks.create_keypair();
        let custodian4 = banks.create_keypair();
        let custodian5 = banks.create_keypair();

        let custodians = vec![
            custodian1.pubkey(),
            custodian2.pubkey(),
            custodian3.pubkey(),
            custodian4.pubkey(),
            custodian5.pubkey(),
        ];

        // Initialize attestation
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            custodians.clone(),
        ).expect("Attestation should initialize");

        // Sign as custodian1
        let tx_result = banks.invoke_instruction(
            reserve_oracle::sign_attestation,
            vec![attestation_keypair, custodian1],
            SignAttestation {
                attestation: attestation_keypair.pubkey(),
                custodian: custodian1.pubkey(),
            },
        );

        assert!(tx_result.is_ok(), "Attestation signing should succeed");

        // Verify signature count
        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        assert_eq!(attestation.unwrap().signature_count, 1);
        assert_eq!(attestation.unwrap().quorum_reached, false);
    }

    #[test]
    fn test_sign_attestation_not_authorized_custodian() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let authorized_custodian = banks.create_keypair();
        let unauthorized_custodian = banks.create_keypair();

        // Initialize with single authorized custodian
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            vec![authorized_custodian.pubkey()],
        ).expect("Attestation should initialize");

        // Try to sign as unauthorized custodian
        let tx_result = banks.invoke_instruction(
            reserve_oracle::sign_attestation,
            vec![attestation_keypair, unauthorized_custodian],
            SignAttestation {
                attestation: attestation_keypair.pubkey(),
                custodian: unauthorized_custodian.pubkey(),
            },
        );

        assert!(tx_result.is_err(), "Unauthorized custodian signing should fail");
    }

    #[test]
    fn test_sign_attestation_already_signed() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let custodian = banks.create_keypair();

        // Initialize
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            vec![custodian.pubkey()],
        ).expect("Attestation should initialize");

        // Sign first time
        banks.invoke_instruction(
            reserve_oracle::sign_attestation,
            vec![attestation_keypair, custodian],
            SignAttestation {
                attestation: attestation_keypair.pubkey(),
                custodian: custodian.pubkey(),
            },
        ).expect("First signing should succeed");

        // Try to sign again
        let tx_result = banks.invoke_instruction(
            reserve_oracle::sign_attestation,
            vec![attestation_keypair, custodian],
            SignAttestation {
                attestation: attestation_keypair.pubkey(),
                custodian: custodian.pubkey(),
            },
        );

        assert!(tx_result.is_err(), "Duplicate signing should fail");
    }

    #[test]
    fn test_sign_attestation_quorum_reached() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let custodians: Vec<Rc<Keypair>> = (0..5)
            .map(|_| Rc::new(banks.create_keypair()))
            .collect();

        let custodian_keys: Vec<Pubkey> = custodians.iter().map(|c| c.pubkey()).collect();

        // Initialize
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            custodian_keys.clone(),
        ).expect("Attestation should initialize");

        // Sign with 3 custodians (quorum)
        for i in 0..3 {
            banks.invoke_instruction(
                reserve_oracle::sign_attestation,
                vec![attestation_keypair, custodians[i.clone()]],
                SignAttestation {
                    attestation: attestation_keypair.pubkey(),
                    custodian: custodians[i.clone()].pubkey(),
                },
            ).expect("Signing should succeed");
        }

        // Verify quorum reached
        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        let attestation_state = attestation.unwrap();
        
        assert_eq!(attestation_state.signature_count, 3);
        assert_eq!(attestation_state.quorum_reached, true);
    }

    #[test]
    fn test_sign_attestation_quorum_not_reached() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let custodian1 = banks.create_keypair();
        let custodian2 = banks.create_keypair();

        // Initialize
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            vec![custodian1.pubkey(), custodian2.pubkey()],
        ).expect("Attestation should initialize");

        // Sign with 2 custodians (below quorum)
        banks.invoke_instruction(
            reserve_oracle::sign_attestation,
            vec![attestation_keypair, custodian1],
            SignAttestation {
                attestation: attestation_keypair.pubkey(),
                custodian: custodian1.pubkey(),
            },
        ).expect("First signing should succeed");

        banks.invoke_instruction(
            reserve_oracle::sign_attestation,
            vec![attestation_keypair, custodian2],
            SignAttestation {
                attestation: attestation_keypair.pubkey(),
                custodian: custodian2.pubkey(),
            },
        ).expect("Second signing should succeed");

        // Verify quorum not reached
        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        let attestation_state = attestation.unwrap();
        
        assert_eq!(attestation_state.signature_count, 2);
        assert_eq!(attestation_state.quorum_reached, false);
    }

    #[test]
    fn test_update_attestation_with_quorum() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let custodians: Vec<Rc<Keypair>> = (0..5)
            .map(|_| Rc::new(banks.create_keypair()))
            .collect();

        let custodian_keys: Vec<Pubkey> = custodians.iter().map(|c| c.pubkey()).collect();

        // Initialize
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            custodian_keys.clone(),
        ).expect("Attestation should initialize");

        // Reach quorum
        for i in 0..3 {
            banks.invoke_instruction(
                reserve_oracle::sign_attestation,
                vec![attestation_keypair, custodians[i.clone()]],
                SignAttestation {
                    attestation: attestation_keypair.pubkey(),
                    custodian: custodians[i.clone()].pubkey(),
                },
            ).expect("Signing should succeed");
        }

        // Update attestation
        let tx_result = banks.invoke_instruction(
            reserve_oracle::update_attestation,
            vec![attestation_keypair, authority],
            UpdateAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_100_000_000_000u64, // New reserves
            950_000_000_000u64,   // New supply
        );

        assert!(tx_result.is_ok(), "Attestation update should succeed");

        // Verify updated values
        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        let attestation_state = attestation.unwrap();
        
        assert_eq!(attestation_state.total_reserves, 1_100_000_000_000u64);
        assert_eq!(attestation_state.total_supply, 950_000_000_000u64);
        assert_eq!(attestation_state.quorum_reached, false);
        assert_eq!(attestation_state.signature_count, 0);
    }

    #[test]
    fn test_update_attestation_without_quorum() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let custodian = banks.create_keypair();

        // Initialize
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            vec![custodian.pubkey()],
        ).expect("Attestation should initialize");

        // Try to update without quorum
        let tx_result = banks.invoke_instruction(
            reserve_oracle::update_attestation,
            vec![attestation_keypair, authority],
            UpdateAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_100_000_000_000u64,
            950_000_000_000u64,
        );

        assert!(tx_result.is_err(), "Update without quorum should fail");
    }

    #[test]
    fn test_update_attestation_unauthorized() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority1 = banks.create_keypair();
        let authority2 = banks.create_keypair();

        // Initialize with authority1
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority1],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority1.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            vec![banks.create_keypair().pubkey()],
        ).expect("Attestation should initialize");

        // Try to update with wrong authority
        let tx_result = banks.invoke_instruction(
            reserve_oracle::update_attestation,
            vec![attestation_keypair, authority2],
            UpdateAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority2.pubkey(),
            },
            1_100_000_000_000u64,
            950_000_000_000u64,
        );

        assert!(tx_result.is_err(), "Update with unauthorized authority should fail");
    }

    #[test]
    fn test_attestation_timestamp() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            vec![banks.create_keypair().pubkey()],
        ).expect("Attestation should initialize");

        // Verify timestamp is set
        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        let attestation_state = attestation.unwrap();
        
        assert!(attestation_state.timestamp > 0, "Timestamp should be set");
        assert_eq!(attestation_state.max_staleness, DEFAULT_MAX_STALENESS);
    }

    #[test]
    fn test_custodian_validation() {
        let mut banks = mock_bankrun::new_banks();
        let attestation_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        let custodian1 = banks.create_keypair();
        let custodian2 = banks.create_keypair();

        // Initialize with specific custodians
        banks.invoke_instruction(
            reserve_oracle::initialize_attestation,
            vec![attestation_keypair, authority],
            InitializeAttestation {
                attestation: attestation_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            1_000_000_000_000u64,
            900_000_000_000u64,
            vec![custodian1.pubkey(), custodian2.pubkey()],
        ).expect("Attestation should initialize");

        // Verify custodians are stored
        let attestation = banks.get_account::<AttestationAccount>(attestation_keypair.pubkey());
        let attestation_state = attestation.unwrap();
        
        assert!(attestation_state.custodians.contains(&custodian1.pubkey()));
        assert!(attestation_state.custodians.contains(&custodian2.pubkey()));
        assert!(!attestation_state.custodians.contains(&authority.pubkey()));
    }
}
