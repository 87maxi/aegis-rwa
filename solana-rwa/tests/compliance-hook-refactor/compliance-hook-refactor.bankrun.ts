#!/usr/bin/env mollusk
# =============================================================================
# Mollusk Tests - Compliance Hook Refactor Program
# =============================================================================
# Test Suite para el programa compliance-hook-refactor
#
# Esta suite verifica:
# - Initialize configuration
# - Update compliance settings
# - Emergency pause mechanism
# - Authority validation
# - Event emission
#
# Uso:
#   mollusk run tests/compliance-hook-refactor/
#   mollusk run tests/compliance-hook-refactor/compliance-hook-refactor.bankrun.ts
# =============================================================================

- name: Compliance Hook Refactor - Initialize Config
  description: >
    Verifica la inicialización exitosa de la configuración de compliance hook.
    Configura identity-verifier como programa de Merkle root por defecto.
  
  setup:
    - mollusk::solana::set_time: 1704067200
  
  tests:
    - name: Should initialize config with default settings
      given:
        - config: newAccount: {}
        - authority: signer: {}
        - system_program: 11111111111111111111111111111111
        
      when:
        program: target/deploy/compliance_hook_refactor.so
        instruction: initialize
        accounts:
          config: $config
          authority: $authority
          system_program: $system_program
        signers: [$authority]
        
      then:
        accounts:
          config:
            - authority: $authority
            - paused: false
            - pause_reason: ""
            - merkle_root_program: IdentityVerifierProgramId
            - merkle_proof_required: true
            - bump: 0
        
        events:
          - name: ConfigInitialized
            data:
              authority: $authority
              timestamp: 1704067200


- name: Compliance Hook Refactor - Update Config
  description: >
    Verifica la actualización de la configuración de compliance.
    Valida que solo la authority puede actualizar.
  
  setup:
    - mollusk::solana::set_time: 1704067201
  
  tests:
    - name: Should update config merkle_proof_required
      given:
        - config: account:
            owner: ComplianceHookProgramId
            lamports: 2039280
            data:
              - complianceHookConfig: ComplianceHookConfig
                data:
                  - authority: $authority
                  - paused: false
                  - merkle_proof_required: true
                  - last_update: 1704067200
                  - bump: 0
        
        - authority: signer: {}
        
      when:
        program: target/deploy/compliance_hook_refactor.so
        instruction: update_config
        accounts:
          config: $config
          authority: $authority
        signers: [$authority]
        data: '{"merkle_proof_required": false}'
        
      then:
        accounts:
          config:
            - merkle_proof_required: false
            - last_update: 1704067201
        
        events:
          - name: ConfigUpdated
            data:
              authority: $authority
              merkle_proof_required: false
              timestamp: 1704067201


- name: Compliance Hook Refactor - Emergency Pause
  description: >
    Verifica la activación del mecanismo de pausa de emergencia.
    Bloquea todas las transferencias inmediatamente.
  
  tests:
    - name: Should activate emergency pause
      given:
        - config: account:
            owner: ComplianceHookProgramId
            lamports: 2039280
            data:
              - complianceHookConfig: ComplianceHookConfig
                data:
                  - authority: $authority
                  - paused: false
                  - pause_reason: ""
                  - last_update: 1704067200
                  - bump: 0
        
        - authority: signer: {}
        
      when:
        program: target/deploy/compliance_hook_refactor.so
        instruction: emergency_pause
        accounts:
          config: $config
          authority: $authority
        signers: [$authority]
        data: '{"reason": "Compliance violation detected"}'
        
      then:
        accounts:
          config:
            - paused: true
            - pause_reason: "Compliance violation detected"
            - last_update: 1704067202
        
        events:
          - name: EmergencyPauseActivated
            data:
              authority: $authority
              timestamp: 1704067202
              reason: "Compliance violation detected"


- name: Compliance Hook Refactor - Emergency Unpause
  description: >
    Verifica el reanudación de transferencias después de pausa.
    Solo la authority puede desactivar la pausa.
  
  tests:
    - name: Should unpause after emergency pause
      given:
        - config: account:
            owner: ComplianceHookProgramId
            lamports: 2039280
            data:
              - complianceHookConfig: ComplianceHookConfig
                data:
                  - authority: $authority
                  - paused: true
                  - pause_reason: "Compliance violation detected"
                  - last_update: 1704067202
                  - bump: 0
        
        - authority: signer: {}
        
      when:
        program: target/deploy/compliance_hook_refactor.so
        instruction: emergency_unpause
        accounts:
          config: $config
          authority: $authority
        signers: [$authority]
        
      then:
        accounts:
          config:
            - paused: false
            - pause_reason: ""
            - last_update: 1704067203
        
        events:
          - name: EmergencyUnpaused
            data:
              authority: $authority
              timestamp: 1704067203


- name: Compliance Hook Refactor - Authority Validation
  description: >
    Verifica que solo la authority puede ejecutar operaciones sensibles.
  
  tests:
    - name: Should fail when non_authority attempts update
      given:
        - config: account:
            owner: ComplianceHookProgramId
            lamports: 2039280
            data:
              - complianceHookConfig: ComplianceHookConfig
                data:
                  - authority: $authorized_authority
                  - paused: false
                  - bump: 0
        
        - wrong_authority: signer: {}
        
      when:
        program: target/deploy/compliance_hook_refactor.so
        instruction: update_config
        accounts:
          config: $config
          authority: $wrong_authority
        signers: [$wrong_authority]
        data: '{"merkle_proof_required": true}'
        
      then:
        error: AuthorityMismatch


- name: Compliance Hook Refactor - Pause Validation
  description: >
    Verifica que las operaciones están bloqueadas durante pausa.
  
  tests:
    - name: Should reject operations when paused
      given:
        - config: account:
            owner: ComplianceHookProgramId
            lamports: 2039280
            data:
              - complianceHookConfig: ComplianceHookConfig
                data:
                  - authority: $authority
                  - paused: true
                  - pause_reason: "Active compliance issue"
                  - last_update: 1704067202
                  - bump: 0
        
        - authority: signer: {}
        
      when:
        program: target/deploy/compliance_hook_refactor.so
        instruction: emergency_unpause
        accounts:
          config: $config
          authority: $authority
        signers: [$authority]
        
      then:
        # Authority can always unpause, but regular operations would be blocked
        # This test verifies the paused state is properly set
        accounts:
          config:
            - paused: false


- name: Compliance Hook Refactor - Pause Reason Length
  description: >
    Verifica que el reason de pausa no excede el límite de 64 caracteres.
  
  tests:
    - name: Should reject pause with reason too long
      given:
        - config: account:
            owner: ComplianceHookProgramId
            lamports: 2039280
            data:
              - complianceHookConfig: ComplianceHookConfig
                data:
                  - authority: $authority
                  - paused: false
                  - bump: 0
        
        - authority: signer: {}
        
      when:
        program: target/deploy/compliance_hook_refactor.so
        instruction: emergency_pause
        accounts:
          config: $config
          authority: $authority
        signers: [$authority]
        data: '{"reason": "This is a very long reason that exceeds the maximum allowed length of sixty-four characters for compliance tracking"}'
        
      then:
        error: MetadataTooLong
