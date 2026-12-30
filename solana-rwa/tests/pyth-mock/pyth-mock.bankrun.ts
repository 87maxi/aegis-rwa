#!/usr/bin/env mollusk
# =============================================================================
# Mollusk Tests - Pyth Mock Program
# =============================================================================
# Test Suite para el programa pyth-mock (Mock Price Oracle)
#
# Esta suite verifica:
# - Initialize price feed
# - Update price data
# - Get current price
# - Price freshness validation
# - Authority validation
#
# Uso:
#   mollusk run tests/pyth-mock/
#   mollusk run tests/pyth-mock/pyth-mock.bankrun.ts
# =============================================================================

- name: Pyth Mock - Initialize Price Feed
  description: >
    Verifica la inicialización exitosa de un precio de ETH/USD.
    El precio mock permite configuración de valores iniciales.
  
  setup:
    - mollusk::solana::set_time: 1704067200
  
  tests:
    - name: Should initialize price feed with default values
      given:
        - price_feed: newAccount: {}
        - authority: signer: {}
        - system_program: 11111111111111111111111111111111
        
      when:
        program: target/deploy/pyth_mock.so
        instruction: initialize_price_feed
        accounts:
          price_feed: $price_feed
          authority: $authority
          system_program: $system_program
        signers: [$authority]
        
      then:
        accounts:
          price_feed:
            - price: 0
            - exponent: 0
            - last_update_slot: 0
            - authority: $authority
        
        events:
          - name: PriceFeedInitialized
            data:
              feed_id: $price_feed
              authority: $authority
              initialized_at: 1704067200


- name: Pyth Mock - Update Price Data
  description: >
    Verifica la actualización de precio con slot freshness check.
    El slot actual debe ser >= slot_last_updated.
  
  setup:
    - mollusk::solana::set_time: 1704067201
  
  tests:
    - name: Should update price successfully
      given:
        - price_feed: account:
            owner: PythMockProgramId
            lamports: 2039280
            data:
              - pythPriceFeed: PythPriceFeed
                data:
                  - price: 100000000  # $100.00 * 10^8
                  - exponent: -8
                  - last_update_slot: 100
                  - slot: 100
                  - authority: $authority
        
        - authority: signer: {}
        
      when:
        program: target/deploy/pyth_mock.so
        instruction: update_price
        accounts:
          price_feed: $price_feed
          authority: $authority
        signers: [$authority]
        data:
          - price: 250000000  # $250.00 * 10^8
            exponent: -8
        
      then:
        accounts:
          price_feed:
            - price: 250000000
            - slot: 101
        
        events:
          - name: PriceUpdated
            data:
              feed_id: $price_feed
              price: 250000000
              slot: 101
              updated_at: 1704067201


- name: Pyth Mock - Get Current Price
  description: >
    Verifica la consulta exitosa del precio actual.
    Retorna el precio y su exponente para calcular valor real.
  
  tests:
    - name: Should get current price
      given:
        - price_feed: account:
            owner: PythMockProgramId
            lamports: 2039280
            data:
              - pythPriceFeed: PythPriceFeed
                data:
                  - price: 450000000
                  - exponent: -8
                  - last_update_slot: 100
                  - slot: 100
                  - authority: $authority
        
      when:
        program: target/deploy/pyth_mock.so
        instruction: get_price
        accounts:
          price_feed: $price_feed
        signers: []
        
      then:
        result:
          - price: 450000000
            exponent: -8


- name: Pyth Mock - Price Slot Validation
  description: >
    Verifica que el slot actual >= last_update_slot.
    Previene uso de datos stale.
  
  tests:
    - name: Should fail when slot is stale
      given:
        - price_feed: account:
            owner: PythMockProgramId
            lamports: 2039280
            data:
              - pythPriceFeed: PythPriceFeed
                data:
                  - price: 100000000
                  - exponent: -8
                  - last_update_slot: 200
                  - slot: 100
                  - authority: $authority
        
        - authority: signer: {}
        
      when:
        program: target/deploy/pyth_mock.so
        instruction: update_price
        accounts:
          price_feed: $price_feed
          authority: $authority
        signers: [$authority]
        data:
          - price: 200000000
            exponent: -8
        
      then:
        error: StaleSlot


- name: Pyth Mock - Price Exponent Validation
  description: >
    Verifica que el exponente está en rango válido (-18 a 8).
    Rango compatible con precios desde nano hasta billones.
  
  tests:
    - name: Should fail when exponent out of range
      given:
        - price_feed: account:
            owner: PythMockProgramId
            lamports: 2039280
            data:
              - pythPriceFeed: PythPriceFeed
                data:
                  - price: 0
                  - exponent: 9  # Too high, max is 8
                  - authority: $authority
        
        - authority: signer: {}
        
      when:
        program: target/deploy/pyth_mock.so
        instruction: update_price
        accounts:
          price_feed: $price_feed
          authority: $authority
        signers: [$authority]
        data:
          - price: 100000000
            exponent: 9
        
      then:
        error: InvalidExponent


- name: Pyth Mock - Authority Validation
  description: >
    Verifica que solo la authority puede actualizar precios.
  
  tests:
    - name: Should fail when non_authority attempts update
      given:
        - price_feed: account:
            owner: PythMockProgramId
            lamports: 2039280
            data:
              - pythPriceFeed: PythPriceFeed
                data:
                  - price: 100000000
                  - exponent: -8
                  - authority: $authorized_authority
        
        - wrong_authority: signer: {}
        
      when:
        program: target/deploy/pyth_mock.so
        instruction: update_price
        accounts:
          price_feed: $price_feed
          authority: $wrong_authority
        signers: [$wrong_authority]
        data:
          - price: 200000000
            exponent: -8
        
      then:
        error: AuthorityMismatch


- name: Pyth Mock - Zero Price Handling
  description: >
    Verifica que se permite precio cero (precio $0.00 válido).
  
  tests:
    - name: Should allow zero price
      given:
        - price_feed: account:
            owner: PythMockProgramId
            lamports: 2039280
            data:
              - pythPriceFeed: PythPriceFeed
                data:
                  - price: 100000000
                  - exponent: -8
                  - authority: $authority
        
        - authority: signer: {}
        
      when:
        program: target/deploy/pyth_mock.so
        instruction: update_price
        accounts:
          price_feed: $price_feed
          authority: $authority
        signers: [$authority]
        data:
          - price: 0
            exponent: -8
        
      then:
        accounts:
          price_feed:
            - price: 0
