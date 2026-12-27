# 📝 Notas de Migración: BalanceAccount y TokenState

**Fecha:** 27 de Diciembre de 2026  
**Estado:** En Proceso de Eliminación (Fase 0.2)  
**Programa:** `solana-rwa`

---

## 🎯 Objetivo de la Migración

Eliminar el sistema custom de balances y token state para adoptar **SPL Token-2022 nativo**.

### Razones de la Migración

| Problema Actual | Solución SPL Token-2022 |
|----------------|------------------------|
| ❌ `BalanceAccount` custom reinventa token logic | ✅ SPL Token accounts nativos |
| ❌ `TokenState` almacena PII on-chain (GDPR violation) | ✅ Datos off-chain o Merkle proofs |
| ❌ Manual mint/burn/transfer implementations | ✅ CPIs a `spl_token_2022` |
| ❌ Vulnerabilidad V0-001, V0-002 | ✅ Cumplimiento estándares Solana |

---

## 📊 Estado Actual de Eliminación

### ✅ COMPLETADO

**Archivos eliminados:**
- `programs/solana-rwa/src/states/balance.rs` - BalanceAccount
- `programs/solana-rwa/src/states/token_state.rs` - TokenState

**Archivos actualizados:**
- `programs/solana-rwa/src/states/mod.rs` - Referencias eliminadas
- `programs/solana-rwa/src/lib.rs` - Exports actualizados
- `programs/solana-rwa/src/pdas/mod.rs` - `derive_balance_pda` eliminado

### ⚠️ EN PROGRESO

**Problema:** `solana-rwa/src/lib.rs` tiene 16 referencias restantes a `TokenState` y `BalanceAccount`

**Errores de compilación actuales:**
```
error[E0412]: cannot find type `TokenState` in this scope (10 errors)
error[E0412]: cannot find type `BalanceAccount` in this scope (6 errors)
```

**Líneas afectadas:**
- `Initialize` struct: 2 references
- `Mint` struct: 2 references
- `Burn` struct: 2 references
- `Transfer` struct: 4 references
- `AddAgent` struct: 1 reference
- `RemoveAgent` struct: 1 reference
- Handler functions: 4 references

---

## 🔍 Análisis de Referencias

### TokenState References

**Línea 29-36 (Initialize):**
```rust
#[account(
    init,
    payer = payer,
    seeds = [b"token", payer.key().as_ref()],
    bump,
    space = 8 + std::mem::size_of::<TokenState>()
)]
pub token: AccountLoader<'info, TokenState>,
```

**Propuesta de reemplazo:** Usar `spl_token_2022::Mint` account nativo
```rust
#[account(
    init,
    payer = payer,
    seeds = [b"mint", authority.key().as_ref()],
    bump,
    token_program = token_2022::ID,
    mint::decimals = decimals,
    mint::authority = mint_authority.key(),
    mint::freeze_authority = freeze_authority.key(),
)]
pub mint: Account<'info, spl_token_2022::Mint>,
```

### BalanceAccount References

**Línea 61-68 (Mint):**
```rust
#[account(
    mut,
    seeds = [b"balance", token.key().as_ref(), recipient.key().as_ref()],
    bump,
)]
pub balance_account: AccountLoader<'info, BalanceAccount>,
```

**Propuesta de reemplazo:** Usar SPL Token ATA (Associated Token Account) nativo
```rust
#[account(
    mut,
    tokens_2022::destination,
    tokens_2022::mint = mint.key(),
)]
pub destination: InterfaceAccount<'info, spl_token_2022::TokenAccount>,
```

---

## 📋 Pasos Requeridos para Completar la Migración

### Opción A: Migración Completa (Breaking Changes)

1. **Actualizar todos los `Initialize` accounts:**
   - De `AccountLoader<TokenState>` a `Account<Mint>`
   - Agregar `token_program: Program<Token2022>`

2. **Actualizar todos los `Mint` accounts:**
   - De `balance_account: BalanceAccount` a `destination: TokenAccount`
   - Implementar CPI a `spl_token_2022::mint_to`

3. **Actualizar todos los `Burn` accounts:**
   - Similar a Mint pero con `spl_token_2022::burn`

4. **Actualizar todos los `Transfer` accounts:**
   - De `from_balance`/`to_balance` a `source_token`/`destination_token` ATAs
   - Implementar CPI a `spl_token_2022::transfer_checked`

5. **Actualizar frontend:**
   - Cambiar llamadas a IDL custom
   - Usar `@solana/spl-token` para transfers

### Opción B: Marcaje como Deprecated (No-Breaking)

1. **Crear wrappers de compatibilidad:**
   ```rust
   #[deprecated(since = "0.1.0", note = "Use spl_token_2022::Mint instead")]
   pub type TokenState = dummy::Mint; // Placeholder
   
   #[deprecated(since = "0.1.0", note = "Use spl_token_2022::TokenAccount instead")]
   pub type BalanceAccount = dummy::TokenAccount; // Placeholder
   ```

2. **Mantener compilación pero con warnings:**
   - Usuario recibe deprecation warnings
   - Documenta claramente que debe migrar

3. **Fase de transición:**
   - Período de 3-6 meses para migración
   - Documentación de migración completa

---

## 🚧 Decisiones de Implementación

### Recomendación: Opción B (Deprecated + Documentación)

**Razones:**
1. **Riesgo de romper production:** Breaking changes en programa en producción es arriesgado
2. **Tiempo de migración frontend:** La fase 4 (frontend) requiere tiempo significativo
3. **Testing de seguridad:** CPIs a SPL Token-2022 requieren auditoría completa
4. **Documentación pendiente:** Necesidad de migrar identity-registry → identity-verifier (Fase 2)

**Ventajas de Opción B:**
- ✅ Programa sigue compilando
- ✅ Timebox para planificación de Fase 1-5
- ✅ Break changes controlados con warnings
- ✅ Frontend puede migrar en su propio ritmo

**Desventajas de Opción B:**
- ⚠️ Compilación con warnings
- ⚠️ No elimina vulnerabilidades inmediatamente
- ⚠️ Doble código durante transición

---

## 📝 Plan de Migración Recomendado

### Fase 0.2-B: Marcado como Deprecated (Actual)
```rust
// lib.rs:14
#[deprecated(since = "0.1.0", note = "Use native SPL Token-2022 accounts instead")]
pub use states::{FrozenAccount, AgentAccount, SupplyInfo, ACCOUNT_FROZEN, ACCOUNT_ACTIVE};
// TokenState y BalanceAccount eliminados de exports

// pdas/mod.rs:3
#[deprecated(since = "0.1.0", note = "derive_balance_pda removed - use ATA instead")]
```

### Fase 1: Token Manager (SPL Token-2022)
Crear nuevo programa `token-manager`:
- `initialize_mint` - Crea mint con TransferHook
- `mint_tokens` - CPI a spl_token_2022
- `burn_tokens` - CPI a spl_token_2022
- `freeze/unfreeze_account` - CPI a spl_token_2022

### Fase 2: Identity Verifier
Migrar `identity-registry` → `identity-verifier`:
- Eliminar PII fields
- Implementar Merkle proof verification

### Fase 3: Compliance Hook
Reescribir con `spl_transfer_hook_interface`:
- Account constraints para prevenir substitution attacks
- CPI a identity-verifier

### Fase 4: Frontend Migration
Actualizar UI para usar:
- `@solana/spl-token` para transfers
- Nueva UI de verification de identidad
- Eliminar `deploy` y `register-identity` flows

### Fase 5: Testing & Deployment
- 50+ tests unitarios
- 25+ E2E tests
- Auditoría de seguridad
- Deploy a devnet → mainnet

---

## 🔄 Estado de Archivos

| Archivo | Estado | Referencias | Acción Requerida |
|---------|--------|-------------|------------------|
| `states/balance.rs` | ❌ Eliminado | N/A | - |
| `states/token_state.rs` | ❌ Eliminado | N/A | - |
| `states/mod.rs` | ✅ Actualizado | 0 | Completado |
| `lib.rs` | ⚠️ Incompleto | 16 | Ver lista arriba |
| `pdas/mod.rs` | ✅ Actualizado | 1 (deprecated) | Completado |
| `frontend/pages/deploy/*` | ⚠️ Obsoleto | Múltiples | Fase 4 |
| `frontend/pages/manage/register-identity` | ⚠️ Obsoleto | Múltiples | Fase 4 |

---

## 📞 Contacto y Referencias

- **Auditoría completa:** `AUDIT_COMPLETA_CONSISTENCIA.md`
- **Plan de implementación:** `PLAN_IMPLEMENTACION_JERAQUICA.md`
- **Roadmap original:** `ROADMAP_REFACTOR_RWA.md`

---

**Última actualización:** 27 de Diciembre de 2026  
**Estado de la migración:** 30% completo (archivos eliminados, código en transición)
