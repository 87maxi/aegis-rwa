#!/usr/bin/env mollusk
# =============================================================================
# Mollusk Tests - Identity Verifier Program
# =============================================================================
# Test Suite para el programa identity-verifier
#
# Esta suite verifica:
# - Update Merkle root functionality
# - Verify Merkle proofs
# - Get current root
# - Update interval enforcement
# - Proof validation
#
# Uso:
#   mollusk run tests/identity-verifier/
#   mollusk run tests/identity-verifier/identity-verifier.bankrun.ts
# =============================================================================

- name: Identity Verifier - Update Root
  description: >
    Verifica la actualización exitosa de la raíz Merkle.
    Valida que solo la update_authority puede actualizar.
  
  setup:
    - mollusk::solana::set_time: 1704067200
  
  tests:
    - name: Should update merkle root successfully
      given:
        - merkle_root: account:
            owner: IdentityVerifierProgramId
            lamports: 2039280
            data:
              - merkleRootState: MerkleRootState
                data:
                  - root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                           0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
                  - last_updated: 0
                  - bump: 1
                  - update_authority: $update_authority
        
        - update_authority: signer: {}
        
      when:
        program: target/deploy/identity_verifier.so
        instruction: update_root
        accounts:
          merkle_root: $merkle_root
          update_authority: $update_authority
        signers: [$update_authority]
        data:
          - new_root: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                       17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
        
      then:
        accounts:
          merkle_root:
            - root: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                    17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
            - last_updated: 1704067200
        
        events:
          - name: MerkleRootUpdated
            data:
              old_root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                         0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
              new_root: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                         17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
              updated_by: $update_authority
              updated_at: 1704067200


- name: Identity Verifier - Update Root Interval Enforcement
  description: >
    Verifica que se requiere el intervalo mínimo entre actualizaciones.
    Por defecto es 3600 segundos (1 hora).
  
  tests:
    - name: Should fail when update too frequently
      given:
        - merkle_root: account:
            owner: IdentityVerifierProgramId
            lamports: 2039280
            data:
              - merkleRootState: MerkleRootState
                data:
                  - root: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                           17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
                  - last_updated: 1704067200  # 1 hour ago
                  - bump: 1
                  - update_authority: $update_authority
        
        - update_authority: signer: {}
        
      when:
        program: target/deploy/identity_verifier.so
        instruction: update_root
        accounts:
          merkle_root: $merkle_root
          update_authority: $update_authority
        signers: [$update_authority]
        data:
          - new_root: [32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17,
                       16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1]
        
      then:
        # Current time is 1704067201, only 1 second passed, need 3600
        error: UpdateTooFrequent


- name: Identity Verifier - Verify Valid Proof
  description: >
    Verifica la validación exitosa de una prueba Merkle válida.
  
  tests:
    - name: Should verify valid merkle proof
      given:
        - merkle_root: account:
            owner: IdentityVerifierProgramId
            lamports: 2039280
            data:
              - merkleRootState: MerkleRootState
                data:
                  - root: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                           17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
                  - last_updated: 1704067200
                  - bump: 1
                  - update_authority: $authority
        
      when:
        program: target/deploy/identity_verifier.so
        instruction: verify_proof
        accounts:
          merkle_root: $merkle_root
        signers: []
        data:
          - proof:
              - [32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17,
                 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1]
              - [16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1,
                 32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17]
              - [24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9,
                 8, 7, 6, 5, 4, 3, 2, 1, 32, 31, 30, 29, 28, 27, 26, 25]
              - [28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13,
                 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 32, 31, 30, 29]
              - [30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15,
                 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 32, 31]
              - [31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16,
                 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 32]
          - leaf: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                   17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
          - index: 0
        
      then:
        result: true
        
        events:
          - name: ProofVerified
            data:
              wallet: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                       17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
              proof_length: 6
              merkle_root: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                           17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
              verified_at: 1704067201


- name: Identity Verifier - Reject Invalid Proof
  description: >
    Verifica que se rechaza una prueba Merkle inválida.
  
  tests:
    - name: Should reject invalid merkle proof
      given:
        - merkle_root: account:
            owner: IdentityVerifierProgramId
            lamports: 2039280
            data:
              - merkleRootState: MerkleRootState
                data:
                  - root: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                           17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
                  - last_updated: 1704067200
                  - bump: 1
                  - update_authority: $authority
        
      when:
        program: target/deploy/identity_verifier.so
        instruction: verify_proof
        accounts:
          merkle_root: $merkle_root
        signers: []
        data:
          - proof:
              - [32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17,
                 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1]
          - leaf: [99, 98, 97, 96, 95, 94, 93, 92, 91, 90, 89, 88, 87, 86, 85, 84,
                   83, 82, 81, 80, 79, 78, 77, 76, 75, 74, 73, 72, 71, 70, 69, 68]
          - index: 0
        
      then:
        result: false
        
        events:
          - name: ProofRejected
            data:
              wallet: [99, 98, 97, 96, 95, 94, 93, 92, 91, 90, 89, 88, 87, 86, 85, 84,
                       83, 82, 81, 80, 79, 78, 77, 76, 75, 74, 73, 72, 71, 70, 69, 68]
              proof_length: 1
              expected_root: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                             17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
              computed_root: [different, computed, root, 32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18,
                             17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1]
              rejected_at: 1704067201


- name: Identity Verifier - Get Root
  description: >
    Verifica la consulta exitosa de la raíz Merkle actual.
  
  tests:
    - name: Should get current merkle root
      given:
        - merkle_root: account:
            owner: IdentityVerifierProgramId
            lamports: 2039280
            data:
              - merkleRootState: MerkleRootState
                data:
                  - root: [10, 20, 30, 40, 50, 60, 70, 80, 90, 100,
                           110, 120, 130, 140, 150, 160, 170, 180, 190, 200,
                           210, 220, 230, 240, 250, 260, 270, 280, 290, 300, 310, 320]
                  - last_updated: 1704067200
                  - bump: 1
                  - update_authority: $authority
        
      when:
        program: target/deploy/identity_verifier.so
        instruction: get_root
        accounts:
          merkle_root: $merkle_root
        signers: []
        
      then:
        result:
          - 10, 20, 30, 40, 50, 60, 70, 80, 90, 100,
            110, 120, 130, 140, 150, 160, 170, 180, 190, 200,
            210, 220, 230, 240, 250, 260, 270, 280, 290, 300, 310, 320


- name: Identity Verifier - Proof Too Long
  description: >
    Verifica que se rechaza una prueba Merkle demasiado larga.
    El máximo soportado es 20 niveles (2^20 = 1,048,576 identities).
  
  tests:
    - name: Should reject proof too long
      given:
        - merkle_root: account:
            owner: IdentityVerifierProgramId
            lamports: 2039280
            data:
              - merkleRootState: MerkleRootState
                data:
                  - root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                           0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
                  - last_updated: 1704067200
                  - bump: 1
                  - update_authority: $authority
        
      when:
        program: target/deploy/identity_verifier.so
        instruction: verify_proof
        accounts:
          merkle_root: $merkle_root
        signers: []
        data:
          - proof:
              # More than 20 levels (exactly 21)
              - [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
              - [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
                 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]
              - [3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
                 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]
              - [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4,
                 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4]
              - [5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5,
                 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5]
              - [6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6,
                 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6]
              - [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
                 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7]
              - [8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
                 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8]
              - [9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
                 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9]
              - [10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10,
                 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10]
              - [11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11,
                 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11]
              - [12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12,
                 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12]
              - [13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13,
                 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13]
              - [14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
                 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14]
              - [15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15,
                 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15]
              - [16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16,
                 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16]
              - [17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17,
                 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]
              - [18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18,
                 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18]
              - [19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19,
                 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19]
              - [20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
                 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20]
              - [21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21,
                 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21]
          - leaf: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                   0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
          - index: 0
        
      then:
        error: ProofTooLong


- name: Identity Verifier - Empty Proof
  description: >
    Verifica que se rechaza una prueba Merkle vacía.
  
  tests:
    - name: Should reject empty proof
      given:
        - merkle_root: account:
            owner: IdentityVerifierProgramId
            lamports: 2039280
            data:
              - merkleRootState: MerkleRootState
                data:
                  - root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                           0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
                  - last_updated: 1704067200
                  - bump: 1
                  - update_authority: $authority
        
      when:
        program: target/deploy/identity_verifier.so
        instruction: verify_proof
        accounts:
          merkle_root: $merkle_root
        signers: []
        data:
          - proof: []
          - leaf: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                   17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
          - index: 0
        
      then:
        error: EmptyProof
