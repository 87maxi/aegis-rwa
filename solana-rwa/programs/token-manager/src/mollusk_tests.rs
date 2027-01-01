//! Token Manager - Mollusk Bankrun Tests
//!
//! Comprehensive unit tests using Mollusk Bankrun framework
//! Tests all token operations: initialize, mint, burn, freeze, thaw
//!
//! Run: `mollusk run` or `cargo test`

#[cfg(test)]
mod tests {
    use anchor_lang::prelude::*;
    use solana_program::{
        system_program,
        sysvar,
    };
    use std::rc::Rc;

    // Test constants
    const INITIAL_SOL: u64 = 1_000_000_000_000; // 1M SOL for tests
    const DEFAULT_DECIMALS: u8 = 6;
    const MAX_SUPPLY: u64 = 1_000_000_000_000_000; // 1B tokens

    #[test]
    fn test_initialize_rwa_mint_success() {
        // Setup test environment
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();

        // Call initialize_rwa_mint
        let tx_result = banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        );

        assert!(tx_result.is_ok(), "Mint initialization should succeed");

        // Verify mint state
        let mint_account = banks.get_account::<spl_token_2022::state::Mint>(mint_keypair.pubkey());
        assert!(mint_account.is_some(), "Mint account should exist");

        let mint = mint_account.unwrap();
        assert_eq!(mint.decimals, DEFAULT_DECIMALS);
    }

    #[test]
    fn test_mint_tokens_success() {
        // Setup mint and accounts
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let destination = banks.create_keypair();

        // Initialize mint first
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        ).expect("Mint initialization should succeed");

        // Create destination ATA
        let amount_to_mint = 1000_000000u64; // 1000 tokens with 6 decimals
        let tx_result = banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, destination],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: destination.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            amount_to_mint,
        );

        assert!(tx_result.is_ok(), "Mint should succeed");

        // Verify balance
        let destination_account = banks.get_account::<spl_token_2022::state::Account>(destination.pubkey());
        assert!(destination_account.is_some(), "Destination account should exist");
        assert_eq!(destination_account.unwrap().amount, amount_to_mint);
    }

    #[test]
    fn test_burn_tokens_success() {
        // Setup with pre-minted tokens
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let source = banks.create_keypair();
        let owner = banks.create_keypair();

        // Initialize mint and mint tokens
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        ).expect("Mint should initialize");

        let initial_amount = 5000_000000u64;
        banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, source],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: source.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            initial_amount,
        ).expect("Initial mint should succeed");

        // Burn tokens
        let burn_amount = 1000_000000u64;
        let tx_result = banks.invoke_instruction(
            token_manager::burn_tokens,
            vec![mint_keypair, source, owner],
            BurnTokens {
                mint: mint_keypair.pubkey(),
                source: source.pubkey(),
                authority: owner.pubkey(),
            },
            burn_amount,
        );

        assert!(tx_result.is_ok(), "Burn should succeed");

        // Verify reduced balance
        let source_account = banks.get_account::<spl_token_2022::state::Account>(source.pubkey());
        assert_eq!(source_account.unwrap().amount, initial_amount - burn_amount);
    }

    #[test]
    fn test_freeze_token_account_success() {
        // Setup with token account
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let token_account = banks.create_keypair();

        // Initialize mint and mint tokens
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        ).expect("Mint should initialize");

        let amount = 1000_000000u64;
        banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, token_account],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: token_account.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            amount,
        ).expect("Mint should succeed");

        // Freeze token account
        let tx_result = banks.invoke_instruction(
            token_manager::freeze_token_account,
            vec![mint_keypair, freeze_authority],
            FreezeAccount {
                token_account: token_account.pubkey(),
                mint: mint_keypair.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
        );

        assert!(tx_result.is_ok(), "Freeze should succeed");

        // Verify frozen state
        let account = banks.get_account::<spl_token_2022::state::Account>(token_account.pubkey());
        assert!(account.unwrap().is_frozen(), "Token account should be frozen");
    }

    #[test]
    fn test_thaw_token_account_success() {
        // Setup frozen token account
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let token_account = banks.create_keypair();

        // Initialize and mint
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        ).expect("Mint should initialize");

        let amount = 1000_000000u64;
        banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, token_account],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: token_account.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            amount,
        ).expect("Mint should succeed");

        // First freeze
        banks.invoke_instruction(
            token_manager::freeze_token_account,
            vec![mint_keypair, freeze_authority],
            FreezeAccount {
                token_account: token_account.pubkey(),
                mint: mint_keypair.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
        ).expect("Freeze should succeed");

        // Then thaw
        let tx_result = banks.invoke_instruction(
            token_manager::thaw_token_account,
            vec![mint_keypair, freeze_authority],
            ThawAccount {
                token_account: token_account.pubkey(),
                mint: mint_keypair.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
        );

        assert!(tx_result.is_ok(), "Thaw should succeed");

        // Verify unfrozen state
        let account = banks.get_account::<spl_token_2022::state::Account>(token_account.pubkey());
        assert!(!account.unwrap().is_frozen(), "Token account should be thawed");
    }

    #[test]
    fn test_mint_zero_amount_rejection() {
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let destination = banks.create_keypair();

        // Initialize mint
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        ).expect("Mint should initialize");

        // Try to mint zero
        let tx_result = banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, destination],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: destination.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            0u64,
        );

        assert!(tx_result.is_err(), "Zero mint should be rejected");
    }

    #[test]
    fn test_burn_zero_amount_rejection() {
        // Setup with pre-minted tokens
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let source = banks.create_keypair();
        let owner = banks.create_keypair();

        // Initialize and mint
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        ).expect("Mint should initialize");

        banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, source],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: source.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            1000_000000u64,
        ).expect("Mint should succeed");

        // Try to burn zero
        let tx_result = banks.invoke_instruction(
            token_manager::burn_tokens,
            vec![mint_keypair, source, owner],
            BurnTokens {
                mint: mint_keypair.pubkey(),
                source: source.pubkey(),
                authority: owner.pubkey(),
            },
            0u64,
        );

        assert!(tx_result.is_err(), "Zero burn should be rejected");
    }

    #[test]
    fn test_mint_supply_cap_validation() {
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let destination1 = banks.create_keypair();
        let destination2 = banks.create_keypair();

        // Initialize mint
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        ).expect("Mint should initialize");

        // Mint up to 90% of supply
        let large_mint = (MAX_SUPPLY * 90) / 100;
        banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, destination1],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: destination1.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            large_mint,
        ).expect("Large mint should succeed");

        // Mint remaining 10%
        let remaining = (MAX_SUPPLY * 10) / 100;
        let tx_result = banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, destination2],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: destination2.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            remaining,
        );

        assert!(tx_result.is_ok(), "Supply cap should allow up to MAX_SUPPLY");
    }

    #[test]
    fn test_multiple_mints_to_different_accounts() {
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let dest1 = banks.create_keypair();
        let dest2 = banks.create_keypair();
        let dest3 = banks.create_keypair();

        // Initialize mint
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIMALS,
        ).expect("Mint should initialize");

        let amount = 1000_000000u64;

        // Mint to 3 different accounts
        for dest in [&dest1, &dest2, &dest3] {
            let tx_result = banks.invoke_instruction(
                token_manager::mint_tokens,
                vec![mint_keypair, mint_authority, *dest],
                MintTokens {
                    mint: mint_keypair.pubkey(),
                    destination: dest.pubkey(),
                    mint_authority: mint_authority.pubkey(),
                },
                amount,
            );
            assert!(tx_result.is_ok(), "Mint to different accounts should succeed");
        }

        // Verify all balances
        assert_eq!(
            banks.get_account::<spl_token_2022::state::Account>(dest1.pubkey()).unwrap().amount,
            amount
        );
        assert_eq!(
            banks.get_account::<spl_token_2022::state::Account>(dest2.pubkey()).unwrap().amount,
            amount
        );
        assert_eq!(
            banks.get_account::<spl_token_2022::state::Account>(dest3.pubkey()).unwrap().amount,
            amount
        );
    }

    #[test]
    fn test_freeze_thaw_cycle() {
        let mut banks = mock_bankrun::new_banks();
        let mint_keypair = banks.create_keypair();
        let mint_authority = banks.create_keypair();
        let freeze_authority = banks.create_keypair();
        let token_account = banks.create_keypair();

        // Initialize and mint
        banks.invoke_instruction(
            token_manager::initialize_rwa_mint,
            vec![mint_keypair, mint_authority, freeze_authority],
            InitializeRwaMint {
                mint: mint_keypair.pubkey(),
                mint_authority: mint_authority.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
            DEFAULT_DECIALS,
        ).expect("Mint should initialize");

        let amount = 1000_000000u64;
        banks.invoke_instruction(
            token_manager::mint_tokens,
            vec![mint_keypair, mint_authority, token_account],
            MintTokens {
                mint: mint_keypair.pubkey(),
                destination: token_account.pubkey(),
                mint_authority: mint_authority.pubkey(),
            },
            amount,
        ).expect("Mint should succeed");

        // Freeze -> Thaw -> Freeze cycle
        banks.invoke_instruction(
            token_manager::freeze_token_account,
            vec![mint_keypair, freeze_authority],
            FreezeAccount {
                token_account: token_account.pubkey(),
                mint: mint_keypair.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
        ).expect("Freeze should succeed");

        banks.invoke_instruction(
            token_manager::thaw_token_account,
            vec![mint_keypair, freeze_authority],
            ThawAccount {
                token_account: token_account.pubkey(),
                mint: mint_keypair.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
        ).expect("Thaw should succeed");

        banks.invoke_instruction(
            token_manager::freeze_token_account,
            vec![mint_keypair, freeze_authority],
            FreezeAccount {
                token_account: token_account.pubkey(),
                mint: mint_keypair.pubkey(),
                freeze_authority: freeze_authority.pubkey(),
            },
        ).expect("Freeze should succeed");

        // Final state should be frozen
        let account = banks.get_account::<spl_token_2022::state::Account>(token_account.pubkey());
        assert!(account.unwrap().is_frozen(), "Account should be frozen after cycle");
    }
}
