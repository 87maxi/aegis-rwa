#!/usr/bin/env mollusk
# =============================================================================
# Mollusk Tests - Token Manager Program
# =============================================================================
# Test Suite para el programa token-manager
#
# Esta suite verifica:
# - Initialize RWA Mint functionality
# - Mint tokens operations
# - Burn tokens operations
# - Freeze/unfreeze token accounts
# - Authority validation
# - Error handling
#
# Uso:
#   mollusk run tests/token-manager/
#   mollusk run tests/token-manager/token-manager.bankrun.ts
# =============================================================================

- name: Token Manager - Initialize RWA Mint
  description: >
    Verifica la creación exitosa de un nuevo RWA mint con SPL Token-2022
    y configura las autoridades de mint y freeze correctamente.
  
  setup:
    - mollusk::solana::set_time: 1704067200  # 2024-01-01 00:00:00 UTC
  
  tests:
    - name: Should initialize RWA mint with provided decimals
      given:
        - mint: newAccount: {}
        - mint_authority: signer: {}
        - freeze_authority: signer: {}
        - system_program: 11111111111111111111111111111111
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: initialize_rwa_mint
        accounts:
          mint: $mint
          mint_authority: $mint_authority
          freeze_authority: $freeze_authority
          system_program: $system_program
          token_program: $token_program
        signers: [$mint_authority, $freeze_authority]
        data: '{"decimals": 6}'

      then:
        accounts:
          mint:
            - owner_is_token_program: true
            - decimals: 6
            - mint_authority: $mint_authority
            - freeze_authority: $freeze_authority
            - is_initialized: true
            - supply: 0

        events:
          - name: MintInitialized
            data:
              mint: $mint
              decimals: 6
              mint_authority: $mint_authority
              freeze_authority: $freeze_authority
              initialized_at: 1704067200


- name: Token Manager - Mint Tokens
  description: >
    Verifica el minting de tokens a una cuenta destino.
    Valida que solo el mint_authority puede realizar mint.
  
  setup:
    - mollusk::solana::set_time: 1704067201
  
  tests:
    - name: Should mint tokens to valid destination
      given:
        - mint: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - mint: Mint
                data:
                  - decimals: 6
                  - mint_authority: $mint_authority
                  - freeze_authority: $freeze_authority
                  - is_initialized: true
            rent_exempt: true
          
        - destination: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - tokenAccount: TokenAccount
                data:
                  - mint: $mint
                  - owner: $receiver
                  - amount: 0
                  - is_native: false
                  - is_frozen: false
                  - delegate: null
                  - delegated_amount: 0
            rent_exempt: true
        
        - mint_authority: signer: {}
        - receiver: signer: {}
        - system_program: 11111111111111111111111111111111
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: mint_tokens
        accounts:
          mint: $mint
          destination: $destination
          mint_authority: $mint_authority
          system_program: $system_program
          token_program: $token_program
        signers: [$mint_authority]
        data: '{"amount": 1000000}'
        
      then:
        accounts:
          mint:
            - supply: 1000000
        
        events:
          - name: MintTokensEvent
            data:
              mint: $mint
              destination: $destination
              mint_authority: $mint_authority
              amount: 1000000
              minted_at: 1704067201


- name: Token Manager - Burn Tokens
  description: >
    Verifica el burn de tokens desde una cuenta fuente.
    Valida que solo el owner de la cuenta puede burnear tokens.
  
  setup:
    - mollusk::solana::set_time: 1704067202
  
  tests:
    - name: Should burn tokens from valid source
      given:
        - mint: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - mint: Mint
                data:
                  - decimals: 6
                  - mint_authority: $mint_authority
                  - freeze_authority: $freeze_authority
                  - supply: 1000000
                  - is_initialized: true
        
        - source: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - tokenAccount: TokenAccount
                data:
                  - mint: $mint
                  - owner: $owner
                  - amount: 500000
                  - is_native: false
                  - is_frozen: false
            rent_exempt: true
        
        - owner: signer: {}
        - system_program: 11111111111111111111111111111111
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: burn_tokens
        accounts:
          mint: $mint
          source: $source
          authority: $owner
          system_program: $system_program
          token_program: $token_program
        signers: [$owner]
        data: '{"amount": 250000}'
        
      then:
        accounts:
          mint:
            - supply: 750000
        
        events:
          - name: BurnTokensEvent
            data:
              mint: $mint
              source: $source
              authority: $owner
              amount: 250000
              burned_at: 1704067202


- name: Token Manager - Freeze Account
  description: >
    Verifica el freeze de una cuenta de token.
    Solo el freeze_authority puede freezeear cuentas.
  
  tests:
    - name: Should freeze token account
      given:
        - mint: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - mint: Mint
                data:
                  - decimals: 6
                  - freeze_authority: $freeze_authority
                  - is_initialized: true
        
        - account: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - tokenAccount: TokenAccount
                data:
                  - mint: $mint
                  - owner: $wallet
                  - amount: 1000000
                  - is_frozen: false
            rent_exempt: true
        
        - freeze_authority: signer: {}
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: freeze_account
        accounts:
          account: $account
          mint: $mint
          freeze_authority: $freeze_authority
          token_program: $token_program
        signers: [$freeze_authority]
        
      then:
        accounts:
          account:
            - is_frozen: true
        
        events:
          - name: AccountFrozenEvent
            data:
              token_account: $account
              mint: $mint
              freeze_authority: $freeze_authority
              frozen_at: 1704067203


- name: Token Manager - Unfreeze Account
  description: >
    Verifica el unfreeze (thaw) de una cuenta previamente freezeada.
    Solo el freeze_authority puede unfreezeear cuentas.
  
  tests:
    - name: Should unfreeze frozen token account
      given:
        - mint: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - mint: Mint
                data:
                  - decimals: 6
                  - freeze_authority: $freeze_authority
                  - is_initialized: true
        
        - account: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - tokenAccount: TokenAccount
                data:
                  - mint: $mint
                  - owner: $wallet
                  - amount: 1000000
                  - is_frozen: true
            rent_exempt: true
        
        - freeze_authority: signer: {}
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: unfreeze_account
        accounts:
          account: $account
          mint: $mint
          freeze_authority: $freeze_authority
          token_program: $token_program
        signers: [$freeze_authority]
        
      then:
        accounts:
          account:
            - is_frozen: false
        
        events:
          - name: AccountUnfrozenEvent
            data:
              token_account: $account
              mint: $mint
              freeze_authority: $freeze_authority
              unfrozen_at: 1704067204


- name: Token Manager - Error Cases
  description: >
    Verifica el manejo de errores para operaciones inválidas.
  
  tests:
    - name: Should fail when amount is zero
      given:
        - mint: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - mint: Mint
                data:
                  - decimals: 6
                  - is_initialized: true
        
        - destination: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - tokenAccount: TokenAccount
                data:
                  - mint: $mint
                  - owner: $receiver
                  - amount: 0
                  - is_frozen: false
            rent_exempt: true
        
        - mint_authority: signer: {}
        - system_program: 11111111111111111111111111111111
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: mint_tokens
        accounts:
          mint: $mint
          destination: $destination
          mint_authority: $mint_authority
          system_program: $system_program
          token_program: $token_program
        signers: [$mint_authority]
        data: '{"amount": 0}'
        
      then:
        error: InvalidAmount


- name: Token Manager - Authority Validation
  description: >
    Verifica que las autoridades correctas sean requeridas para operaciones.
  
  tests:
    - name: Should fail when non_authority attempts mint
      given:
        - mint: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - mint: Mint
                data:
                  - decimals: 6
                  - mint_authority: $authorized_mint_authority
                  - is_initialized: true
        
        - destination: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - tokenAccount: TokenAccount
                data:
                  - mint: $mint
                  - owner: $receiver
                  - amount: 0
                  - is_frozen: false
            rent_exempt: true
        
        - wrong_authority: signer: {}
        - system_program: 11111111111111111111111111111111
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: mint_tokens
        accounts:
          mint: $mint
          destination: $destination
          mint_authority: $wrong_authority
          system_program: $system_program
          token_program: $token_program
        signers: [$wrong_authority]
        data: '{"amount": 1000}'
        
      then:
        error: MintAuthorityMismatch


- name: Token Manager - Supply Cap Enforcement
  description: >
    Verifica que se respeta el cap de suministro máximo (1B tokens con 6 decimales).
  
  tests:
    - name: Should fail when supply exceeds maximum
      given:
        - mint: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - mint: Mint
                data:
                  - decimals: 6
                  - mint_authority: $mint_authority
                  - supply: 999999999000000  # Almost at max (1B tokens with 6 decimals)
                  - is_initialized: true
        
        - destination: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - tokenAccount: TokenAccount
                data:
                  - mint: $mint
                  - owner: $receiver
                  - amount: 0
            rent_exempt: true
        
        - mint_authority: signer: {}
        - system_program: 11111111111111111111111111111111
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: mint_tokens
        accounts:
          mint: $mint
          destination: $destination
          mint_authority: $mint_authority
          system_program: $system_program
          token_program: $token_program
        signers: [$mint_authority]
        data: '{"amount": 1000000}'
        
      then:
        error: SupplyCapExceeded


- name: Token Manager - Freeze Authority Validation
  description: >
    Verifica que solo el freeze_authority puede freezear/unfreezear cuentas.
  
  tests:
    - name: Should fail when non_freeze_authority attempts freeze
      given:
        - mint: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - mint: Mint
                data:
                  - decimals: 6
                  - freeze_authority: $authorized_freeze_authority
                  - is_initialized: true
        
        - account: account:
            owner: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
            lamports: 2039280
            data:
              - tokenAccount: TokenAccount
                data:
                  - mint: $mint
                  - owner: $wallet
                  - amount: 1000000
                  - is_frozen: false
            rent_exempt: true
        
        - wrong_authority: signer: {}
        - token_program: TokenkeqQfeYyiNwZb4AosdX2HnkVGG633AopD6P75oN4
        
      when:
        program: target/deploy/solana_rwa.so
        instruction: freeze_account
        accounts:
          account: $account
          mint: $mint
          freeze_authority: $wrong_authority
          token_program: $token_program
        signers: [$wrong_authority]
        
      then:
        error: FreezeAuthorityMismatch
