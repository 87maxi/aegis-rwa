# 📋 Fase 3 - Compliance Hook con Interface Oficial

**Estado:** Pendiente (depende de Fase 1 y Fase 2 completadas)  
**Fecha:** 27 de Diciembre de 2026  
**Bloqueo:** E0283 en spl-token-2022 requiere workaround

---

## 🎯 Objetivo

Reescribir el compliance-hook usando la interface oficial `spl-transfer-hook-interface` con:
- Account constraints seguros para prevenir substitution attacks
- CPI al identity-verifier para verificación de Merkle proofs
- Zero manual deserialization de AccountInfo

---

## 🏗️ Arquitectura Planeada

### Contexto Seguro con Anchor

```rust
#[derive(Accounts)]
pub struct ExecuteTransferHook<'info> {
    #[account(
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, ConfigAccount>,

    #[account(
        seeds = [b"merkle_root"],
        bump,
        owner = identity_verifier::ID  // ✅ Previene substitution
    )]
    pub merkle_root: Account<'info, identity_verifier::MerkleRootState>,

    #[account(mut)]
    pub source_token: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub destination_token: InterfaceAccount<'info, TokenAccount>,

    #[account(constraint = token_program.key() == &spl_token_2022::ID)]
    pub token_program: Program<'info, Token2022>,

    pub identity_verifier_program: Program<'info, identity_verifier::program::IdentityVerifier>,
}
```

---

## 📝 Instrucciones a Implementar

### 1. execute (Interface Oficial)

```rust
#[interface(spl_transfer_hook_interface::execute)]
pub fn execute_transfer_hook<'info>(
    ctx: Context<ExecuteTransferHook<'info>>,
    transfer_hook_data: Vec<u8>,
) -> Result<()> {
    let config = &ctx.accounts.config;
    
    // 1. Check pause
    require!(!config.paused, ErrorCode::TransferPaused);
    
    // 2. Extraer proof de transfer_hook_data
    let proof: Vec<[u8; 32]> = borsh::from_slice(&transfer_hook_data)?;
    
    // 3. CPI a identity-verifier
    let verification_ctx = CPIContext::new(
        ctx.accounts.identity_verifier_program.to_account_info(),
        identity_verifier::cpi::contexts::VerifyProof {
            merkle_root: ctx.accounts.merkle_root.to_account_info(),
        },
    );
    
    let result = identity_verifier::cpi::verify_proof(
        verification_ctx,
        proof,
        source_token.owner.to_bytes(),
        0,
    )?;
    
    require!(result, ErrorCode::KycNotVerified);
    
    // 4. Emit events
    emit!(TransferValidated {
        sender: source_token.owner,
        receiver: destination_token.owner,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}
```

---

## 🧪 Tests a Implementar

```rust
#[tokio::test]
async fn test_execute_transfer_hook_valid_proof() {
    // Setup: mint con TransferHook, identity registred, proof válido
    // Execute: transfer con proof válido
    // Assert: transaction exitó, TransferValidated emitido
}

#[tokio::test]
async fn test_execute_transfer_hook_invalid_proof() {
    // Setup: mint con TransferHook, proof inválido
    // Execute: transfer con proof inválido
    // Assert: transaction falló con KycNotVerified error
}

#[tokio::test]
async fn test_account_substitution_attack() {
    // Setup: attacker crea cuenta falsa
    // Execute: intenta pasar cuenta falsa como merkle_root
    // Assert: transaction falló por constraint owner
}
```

---

## ⚠️ Bloqueo Activo: E0283

El error `E0283: type annotations needed` en `spl-token-2022` impide la compilación del compliance-hook.

### Workaround Propuesto

1. **Option A:** Revertir a Rust 1.86 (sin Edition 2024)
   ```toml
   [toolchain]
   channel = "1.86.0"
   ```

2. **Option B:** Usar nightly más reciente
   ```toml
   [toolchain]
   channel = "nightly-2025-03-01"  // Cuando fix esté disponible
   ```

3. **Option C:** Documentar y proceder sin compliance-hook funcional
   - Completar Fases 1-2-4
   - Agregar compliance-hook como feature opcional
   - Deploys sin verification de identidad

---

## 📋 Criterios de Aceptación

- [ ] Compliance-hook compila sin errors
- [ ] Zero `try_from_slice` manual en AccountInfo
- [ ] Owner constraints activas para todas las accounts
- [ ] CPI a identity-verifier funciona
- [ ] Account substitution attack prevented
- [ ] CU consumption < 50,000
- [ ] 5+ tests de integración passing
- [ ] Documentation actualizada

---

**Estado:** Bloqueado por E0283 en spl-token-2022  
**Acción Requerida:** Workaround o actualización de Rust toolchain
