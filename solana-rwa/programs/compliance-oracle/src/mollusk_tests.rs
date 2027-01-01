//! Compliance Oracle - Mollusk Bankrun Tests
//!
//! Comprehensive unit tests for OFAC sanctions and PEP checks
//! Tests oracle initialization, sanctions list updates, and compliance status checks
//!
//! Run: `mollusk run` or `cargo test`

#[cfg(test)]
mod tests {
    use anchor_lang::prelude::*;

    // Test constants
    const DEFAULT_MAX_STALENESS: i64 = 7 * 24 * 3600; // 7 days in seconds
    const MAX_SANCTIONED: usize = 50;

    #[test]
    fn test_initialize_oracle_success() {
        // Setup test environment
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize oracle
        let tx_result = banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        );

        assert!(tx_result.is_ok(), "Oracle initialization should succeed");

        // Verify oracle state
        let oracle = banks.get_account::<ComplianceOracleState>(oracle_keypair.pubkey());
        assert!(oracle.is_some(), "Oracle account should exist");

        let oracle_state = oracle.unwrap();
        assert_eq!(oracle_state.authority, authority.pubkey());
        assert_eq!(oracle_state.ofac_list_version, 0);
        assert_eq!(oracle_state.pep_enabled, true);
        assert_eq!(oracle_state.max_staleness, DEFAULT_MAX_STALENESS);
    }

    #[test]
    fn test_update_ofac_list_success() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let test_authority = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Create sanctioned addresses
        let sanctioned_count = 10;
        let sanctioned_addresses: Vec<Pubkey> = (0..sanctioned_count)
            .map(|i| {
                let mut pubkey = [0u8; 32];
                pubkey[31] = i as u8;
                Pubkey::new_from_array(pubkey)
            })
            .collect();

        // Update OFAC list
        let tx_result = banks.invoke_instruction(
            compliance_oracle::update_ofac_list,
            vec![oracle_keypair, authority],
            UpdateOFAC {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            sanctioned_addresses.clone(),
        );

        assert!(tx_result.is_ok(), "OFAC list update should succeed");

        // Verify oracle state
        let oracle = banks.get_account::<ComplianceOracleState>(oracle_keypair.pubkey());
        assert_eq!(oracle.unwrap().sanctioned_count, sanctioned_count as u16);
        assert_eq!(oracle.unwrap().ofac_list_version, 1);
    }

    #[test]
    fn test_update_ofac_list_max_exceeded() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Try to update with too many addresses (>50)
        let too_many_addresses: Vec<Pubkey> = (0..51)
            .map(|i| {
                let mut pubkey = [0u8; 32];
                pubkey[31] = i as u8;
                Pubkey::new_from_array(pubkey)
            })
            .collect();

        let tx_result = banks.invoke_instruction(
            compliance_oracle::update_ofac_list,
            vec![oracle_keypair, authority],
            UpdateOFAC {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            too_many_addresses,
        );

        assert!(tx_result.is_err(), "OFAC update with too many addresses should fail");
    }

    #[test]
    fn test_update_ofac_list_unauthorized() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let unauthorized = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Try to update with wrong authority
        let sanctioned_addresses: Vec<Pubkey> = vec![
            [1u8; 32],
            [2u8; 32],
        ];

        let tx_result = banks.invoke_instruction(
            compliance_oracle::update_ofac_list,
            vec![oracle_keypair, unauthorized],
            UpdateOFAC {
                oracle: oracle_keypair.pubkey(),
                authority: unauthorized.pubkey(),
            },
            sanctioned_addresses,
        );

        assert!(tx_result.is_err(), "Unauthorized OFAC update should fail");
    }

    #[test]
    fn test_toggle_pep_check_enabled_to_disabled() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Toggle PEP check off
        let tx_result = banks.invoke_instruction(
            compliance_oracle::toggle_pep_check,
            vec![oracle_keypair, authority],
            TogglePEP {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            false,
        );

        assert!(tx_result.is_ok(), "Toggle PEP off should succeed");

        // Verify PEP disabled
        let oracle = banks.get_account::<ComplianceOracleState>(oracle_keypair.pubkey());
        assert_eq!(oracle.unwrap().pep_enabled, false);
    }

    #[test]
    fn test_toggle_pep_check_disabled_to_enabled() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Toggle off then on
        banks.invoke_instruction(
            compliance_oracle::toggle_pep_check,
            vec![oracle_keypair, authority],
            TogglePEP {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            false,
        ).expect("Toggle off should succeed");

        let tx_result = banks.invoke_instruction(
            compliance_oracle::toggle_pep_check,
            vec![oracle_keypair, authority],
            TogglePEP {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            true,
        );

        assert!(tx_result.is_ok(), "Toggle PEP on should succeed");

        // Verify PEP enabled
        let oracle = banks.get_account::<ComplianceOracleState>(oracle_keypair.pubkey());
        assert_eq!(oracle.unwrap().pep_enabled, true);
    }

    #[test]
    fn test_get_compliance_status_clear_address() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let clear_address = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Get compliance status
        let tx_result = banks.invoke_instruction(
            compliance_oracle::get_compliance_status,
            vec![oracle_keypair, clear_address],
            GetStatus {
                oracle: oracle_keypair.pubkey(),
                signer: clear_address.pubkey(),
            },
            clear_address.pubkey(),
        );

        assert!(tx_result.is_ok(), "Status check should succeed");

        let status = tx_result.unwrap();
        assert_eq!(status.is_sanctioned, false);
        assert_eq!(status.pep_enabled, true);
        assert_eq!(status.staleness, 0);
        assert_eq!(status.is_stale, false);
    }

    #[test]
    fn test_get_compliance_status_sanctioned_address() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let sanctioned_address = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Add address to sanctions list
        let sanctioned_addresses = vec![sanctioned_address.pubkey()];
        banks.invoke_instruction(
            compliance_oracle::update_ofac_list,
            vec![oracle_keypair, authority],
            UpdateOFAC {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            sanctioned_addresses,
        ).expect("OFAC update should succeed");

        // Get compliance status
        let tx_result = banks.invoke_instruction(
            compliance_oracle::get_compliance_status,
            vec![oracle_keypair, sanctioned_address],
            GetStatus {
                oracle: oracle_keypair.pubkey(),
                signer: sanctioned_address.pubkey(),
            },
            sanctioned_address.pubkey(),
        );

        assert!(tx_result.is_ok(), "Status check should succeed");

        let status = tx_result.unwrap();
        assert_eq!(status.is_sanctioned, true);
    }

    #[test]
    fn test_check_ofac_with_result_clear() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let clear_address = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Check OFAC
        let tx_result = banks.invoke_instruction(
            compliance_oracle::check_ofac_with_result,
            vec![oracle_keypair, clear_address],
            GetStatus {
                oracle: oracle_keypair.pubkey(),
                signer: clear_address.pubkey(),
            },
            clear_address.pubkey(),
        );

        assert!(tx_result.is_ok(), "OFAC check should succeed");

        let result = tx_result.unwrap();
        assert_eq!(result.is_sanctioned, false);
        assert_eq!(result.is_valid, true);
        assert_eq!(result.message, "Address clear");
    }

    #[test]
    fn test_check_ofac_with_result_sanctioned() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let sanctioned_address = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Add address to sanctions list
        let sanctioned_addresses = vec![sanctioned_address.pubkey()];
        banks.invoke_instruction(
            compliance_oracle::update_ofac_list,
            vec![oracle_keypair, authority],
            UpdateOFAC {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            sanctioned_addresses,
        ).expect("OFAC update should succeed");

        // Check OFAC
        let tx_result = banks.invoke_instruction(
            compliance_oracle::check_ofac_with_result,
            vec![oracle_keypair, sanctioned_address],
            GetStatus {
                oracle: oracle_keypair.pubkey(),
                signer: sanctioned_address.pubkey(),
            },
            sanctioned_address.pubkey(),
        );

        assert!(tx_result.is_ok(), "OFAC check should succeed");

        let result = tx_result.unwrap();
        assert_eq!(result.is_sanctioned, true);
        assert_eq!(result.is_valid, false);
        assert_eq!(result.message, "Address found on OFAC sanctions list");
    }

    #[test]
    fn test_ofac_list_version_increment() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // First update
        banks.invoke_instruction(
            compliance_oracle::update_ofac_list,
            vec![oracle_keypair, authority],
            UpdateOFAC {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            vec![[1u8; 32]],
        ).expect("First update should succeed");

        let oracle = banks.get_account::<ComplianceOracleState>(oracle_keypair.pubkey());
        assert_eq!(oracle.unwrap().ofac_list_version, 1);

        // Second update
        banks.invoke_instruction(
            compliance_oracle::update_ofac_list,
            vec![oracle_keypair, authority],
            UpdateOFAC {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            vec![[2u8; 32]],
        ).expect("Second update should succeed");

        let oracle = banks.get_account::<ComplianceOracleState>(oracle_keypair.pubkey());
        assert_eq!(oracle.unwrap().ofac_list_version, 2);
    }

    #[test]
    fn test_multiple_sanctioned_addresses() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Create multiple sanctioned addresses
        let sanctioned_addresses: Vec<Pubkey> = (0..20)
            .map(|i| {
                let mut pubkey = [0u8; 32];
                pubkey[31] = i as u8;
                Pubkey::new_from_array(pubkey)
            })
            .collect();

        // Update OFAC list
        banks.invoke_instruction(
            compliance_oracle::update_ofac_list,
            vec![oracle_keypair, authority],
            UpdateOFAC {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            sanctioned_addresses.clone(),
        ).expect("OFAC update should succeed");

        // Verify all addresses are sanctioned
        for sanctioned_addr in sanctioned_addresses {
            let tx_result = banks.invoke_instruction(
                compliance_oracle::get_compliance_status,
                vec![oracle_keypair, sanctioned_addr],
                GetStatus {
                    oracle: oracle_keypair.pubkey(),
                    signer: sanctioned_addr.pubkey(),
                },
                sanctioned_addr.pubkey(),
            );

            let status = tx_result.unwrap();
            assert!(status.is_sanctioned, "Address should be sanctioned");
        }
    }

    #[test]
    fn test_compliance_status_staleness() {
        let mut banks = mock_bankrun::new_banks();
        let oracle_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize oracle
        banks.invoke_instruction(
            compliance_oracle::initialize,
            vec![oracle_keypair, authority],
            Initialize {
                oracle: oracle_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Oracle should initialize");

        // Get status (should have 0 staleness)
        let clear_address = banks.create_keypair();
        let tx_result = banks.invoke_instruction(
            compliance_oracle::get_compliance_status,
            vec![oracle_keypair, clear_address],
            GetStatus {
                oracle: oracle_keypair.pubkey(),
                signer: clear_address.pubkey(),
            },
            clear_address.pubkey(),
        );

        assert!(tx_result.is_ok(), "Status check should succeed");

        let status = tx_result.unwrap();
        assert_eq!(status.staleness, 0);
        assert_eq!(status.is_stale, false);
    }
}
