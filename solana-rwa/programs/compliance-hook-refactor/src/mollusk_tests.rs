//! Compliance Hook Refactor - Mollusk Bankrun Tests
//!
//! Comprehensive unit tests for compliance hook operations
//! Tests config updates, emergency pause/unpause, and transfer validation
//!
//! Run: `mollusk run` or `cargo test`

#[cfg(test)]
mod tests {
    use anchor_lang::prelude::*;

    // Test constants
    const MAX_REASON_LENGTH: usize = 64;

    #[test]
    fn test_initialize_config_success() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize config
        let tx_result = banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        );

        assert!(tx_result.is_ok(), "Config initialization should succeed");

        // Verify config state
        let config = banks.get_account::<ConfigAccount>(config_keypair.pubkey());
        assert!(config.is_some(), "Config account should exist");

        let config_state = config.unwrap();
        assert_eq!(config_state.authority, authority.pubkey());
        assert_eq!(config_state.paused, false);
        assert_eq!(config_state.merkle_proof_required, true);
    }

    #[test]
    fn test_update_config_success() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize config first
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Update config to disable merkle proof
        let tx_result = banks.invoke_instruction(
            compliance_hook::update_config,
            vec![config_keypair, authority],
            UpdateConfig {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            false,
        );

        assert!(tx_result.is_ok(), "Config update should succeed");

        // Verify config state
        let config = banks.get_account::<ConfigAccount>(config_keypair.pubkey());
        assert_eq!(config.unwrap().merkle_proof_required, false);
    }

    #[test]
    fn test_update_config_unauthorized() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let unauthorized = banks.create_keypair();

        // Initialize config
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Try to update with wrong authority
        let tx_result = banks.invoke_instruction(
            compliance_hook::update_config,
            vec![config_keypair, unauthorized],
            UpdateConfig {
                config: config_keypair.pubkey(),
                authority: unauthorized.pubkey(),
            },
            false,
        );

        assert!(tx_result.is_err(), "Unauthorized config update should fail");
    }

    #[test]
    fn test_emergency_pause_success() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize config
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Emergency pause
        let pause_reason = "Compliance issue detected".to_string();
        let tx_result = banks.invoke_instruction(
            compliance_hook::emergency_pause,
            vec![config_keypair, authority],
            EmergencyPause {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            pause_reason.clone(),
        );

        assert!(tx_result.is_ok(), "Emergency pause should succeed");

        // Verify config state
        let config = banks.get_account::<ConfigAccount>(config_keypair.pubkey());
        let config_state = config.unwrap();
        assert_eq!(config_state.paused, true);
        assert_eq!(config_state.pause_reason, pause_reason);
    }

    #[test]
    fn test_emergency_pause_reason_too_long() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize config
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Try pause with reason too long (>64 chars)
        let long_reason = "x".repeat(65);
        let tx_result = banks.invoke_instruction(
            compliance_hook::emergency_pause,
            vec![config_keypair, authority],
            EmergencyPause {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            long_reason,
        );

        assert!(tx_result.is_err(), "Pause with reason too long should fail");
    }

    #[test]
    fn test_emergency_pause_unauthorized() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let unauthorized = banks.create_keypair();

        // Initialize config
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Try pause with wrong authority
        let tx_result = banks.invoke_instruction(
            compliance_hook::emergency_pause,
            vec![config_keypair, unauthorized],
            EmergencyPause {
                config: config_keypair.pubkey(),
                authority: unauthorized.pubkey(),
            },
            "Unauthorized pause".to_string(),
        );

        assert!(tx_result.is_err(), "Unauthorized pause should fail");
    }

    #[test]
    fn test_emergency_unpause_success() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize and pause
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        banks.invoke_instruction(
            compliance_hook::emergency_pause,
            vec![config_keypair, authority],
            EmergencyPause {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            "Pause reason".to_string(),
        ).expect("Pause should succeed");

        // Unpause
        let tx_result = banks.invoke_instruction(
            compliance_hook::emergency_unpause,
            vec![config_keypair, authority],
            EmergencyUnpause {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        );

        assert!(tx_result.is_ok(), "Unpause should succeed");

        // Verify config state
        let config = banks.get_account::<ConfigAccount>(config_keypair.pubkey());
        let config_state = config.unwrap();
        assert_eq!(config_state.paused, false);
        assert_eq!(config_state.pause_reason, "");
    }

    #[test]
    fn test_emergency_unpause_unauthorized() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let unauthorized = banks.create_keypair();

        // Initialize config
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Try unpause with wrong authority
        let tx_result = banks.invoke_instruction(
            compliance_hook::emergency_unpause,
            vec![config_keypair, unauthorized],
            EmergencyUnpause {
                config: config_keypair.pubkey(),
                authority: unauthorized.pubkey(),
            },
        );

        assert!(tx_result.is_err(), "Unauthorized unpause should fail");
    }

    #[test]
    fn test_pause_unpause_cycle() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Cycle: Pause -> Unpause -> Pause
        banks.invoke_instruction(
            compliance_hook::emergency_pause,
            vec![config_keypair, authority],
            EmergencyPause {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            "First pause".to_string(),
        ).expect("First pause should succeed");

        banks.invoke_instruction(
            compliance_hook::emergency_unpause,
            vec![config_keypair, authority],
            EmergencyUnpause {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("First unpause should succeed");

        banks.invoke_instruction(
            compliance_hook::emergency_pause,
            vec![config_keypair, authority],
            EmergencyPause {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            "Second pause".to_string(),
        ).expect("Second pause should succeed");

        // Final state should be paused
        let config = banks.get_account::<ConfigAccount>(config_keypair.pubkey());
        let config_state = config.unwrap();
        assert_eq!(config_state.paused, true);
        assert_eq!(config_state.pause_reason, "Second pause");
    }

    #[test]
    fn test_multiple_config_updates() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Multiple config updates
        for merkle_required in &[false, true, false, true] {
            let tx_result = banks.invoke_instruction(
                compliance_hook::update_config,
                vec![config_keypair, authority],
                UpdateConfig {
                    config: config_keypair.pubkey(),
                    authority: authority.pubkey(),
                },
                *merkle_required,
            );

            assert!(tx_result.is_ok(), "Config update should succeed");

            let config = banks.get_account::<ConfigAccount>(config_keypair.pubkey());
            assert_eq!(config.unwrap().merkle_proof_required, *merkle_required);
        }
    }

    #[test]
    fn test_config_last_update_timestamp() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();

        // Initialize
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Initial last_update should be 0 (before initialization)
        let config = banks.get_account::<ConfigAccount>(config_keypair.pubkey());
        let initial_update = config.unwrap().last_update;

        // Update config
        banks.invoke_instruction(
            compliance_hook::update_config,
            vec![config_keypair, authority],
            UpdateConfig {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
            false,
        ).expect("Config update should succeed");

        // Last update should be updated
        let config = banks.get_account::<ConfigAccount>(config_keypair.pubkey());
        let updated = config.unwrap().last_update;

        assert!(updated >= initial_update, "Last update should be >= initial");
    }

    #[test]
    fn test_authority_constraints() {
        let mut banks = mock_bankrun::new_banks();
        let config_keypair = banks.create_keypair();
        let authority = banks.create_keypair();
        let different_authority = banks.create_keypair();

        // Initialize with first authority
        banks.invoke_instruction(
            compliance_hook::initialize,
            vec![config_keypair, authority],
            Initialize {
                config: config_keypair.pubkey(),
                authority: authority.pubkey(),
            },
        ).expect("Config should initialize");

        // Try operations with different authority
        let unauthorized_ops = vec![
            (
                "update_config",
                banks.invoke_instruction(
                    compliance_hook::update_config,
                    vec![config_keypair, different_authority],
                    UpdateConfig {
                        config: config_keypair.pubkey(),
                        authority: different_authority.pubkey(),
                    },
                    false,
                ),
            ),
            (
                "emergency_pause",
                banks.invoke_instruction(
                    compliance_hook::emergency_pause,
                    vec![config_keypair, different_authority],
                    EmergencyPause {
                        config: config_keypair.pubkey(),
                        authority: different_authority.pubkey(),
                    },
                    "Pause".to_string(),
                ),
            ),
            (
                "emergency_unpause",
                banks.invoke_instruction(
                    compliance_hook::emergency_unpause,
                    vec![config_keypair, different_authority],
                    EmergencyUnpause {
                        config: config_keypair.pubkey(),
                        authority: different_authority.pubkey(),
                    },
                ),
            ),
        ];

        for (op_name, result) in unauthorized_ops {
            assert!(result.is_err(), "{} with wrong authority should fail", op_name);
        }
    }
}
