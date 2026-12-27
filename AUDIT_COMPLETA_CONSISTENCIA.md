# 📋 Auditoría Completa de Consistencia - Aegis RWA Refactoring

**Fecha de Auditoría:** 27 de Diciembre de 2026  
**Versión del Documento:** 1.0.0  
**Estado Actual:** Workspace con ERRORES DE COMPILACIÓN CRÍTICOS  

---

## 🔍 Resumen Ejecutivo

El proyecto **aegis-rwa** presenta problemas críticos que bloquean completamente la compilación del workspace. Se identificaron **3 categorías principales de bloqueos**:

1. **Bloqueo Crítico #1**: Dependencias incompatibles de `spl-token-2022` con conflictos de tipo
2. **Bloqueo Crítico #2**: Warnings de clippy en múltiples programas por `unexpected-cfgs`
3. **Bloqueo Arquitectónico**: Implementación custom de balances que viola estándares SPL Token-2022

---

## 🚨 Bloqueos Críticos Identificados

### 🚫 BLOQUEO #1: Conflictos de Compilación en spl-token-2022

**Archivo Afectado:** `solana-rwa/Cargo.toml`  
**Error:** `E0283: type annotations needed`

#### Detalle del Error
```
error[E0283]: type annotations needed
   --> /home/maxi/.cargo/registry/src/.../spl-token-2022-3.0.5/src/extension/transfer_fee/mod.rs:139:51
    |
139 |         if epoch >= self.newer_transfer_fee.epoch.into() {
    |                  --                               ^^^^
    |                  |
    |                  type must be known at this point
    |
    = note: multiple `impl`s satisfying `u64: PartialOrd<_>` found in the following crates: `core`, `wasm_bindgen`:
            - impl PartialOrd for u64;
            - impl PartialOrd<wasm_bindgen::safe_integer::SafeInteger<u64>> for u64;
```

#### Análisis Técnico
- **Causa Raíz:** Versión `spl-token-2022 = "1.0.0"` en `workspace.dependencies` es incompatible con `anchor-spl = "0.30.1"`
- **Conflictos Detectados:**
  - `spl-token-2022 v1.0.0` (versión específica del workspace)
  - `spl-token-2022 v3.0.5` (transitiva de `anchor-spl`)
  - `spl-transfer-hook-interface v0.3` (versión muy antigua, debería ser `v0.6.x`)
  - `spl-transfer-hook-interface v0.6.5` (transitiva de `anchor-spl`)

#### Solución Requerida
Actualizar `Cargo.toml` para usar versiones compatibles:
```toml
[workspace.dependencies]
anchor-lang = "0.30.1"
anchor-spl = "0.30.1"
spl-token-2022 = "3.0.5"  # ✅ Version compatible con anchor-spl 0.30.1
spl-transfer-hook-interface = "0.6.5"  # ✅ Última versión estable
spl-token = "4.0.0"
```

---

### 🚫 BLOQUEO #2: Warnings de Clippy - `unexpected-cfgs`

**Archivos Afectados:** Múltiples programas del workspace

#### Programa: `pyth-mock`
**Archivo:** `programs/pyth-mock/src/lib.rs:40`

```rust
#[program]  // ← Error en línea 40
```

**Errores:**
```
error: unexpected `cfg` condition value: `custom-heap`
error: unexpected `cfg` condition value: `solana`
error: unexpected `cfg` condition value: `custom-panic`
```

**Causa:** Versión de `solana-program` con macros obsoletas que generan `cfg` inesperados en Rust 2024.

#### Programa: `compliance-oracle`
**Archivo:** `programs/compliance-oracle/src/lib.rs:25`

Mismos errores de `unexpected-cfgs` que `pyth-mock`.

#### Solución Requerida
Opción A: Añadir `#[allow(unexpected_cfgs)]` en cada programa
```rust
#![allow(unexpected_cfgs)]

#[program]
pub mod pyth_mock { ... }
```

Opción B (Recomendada): Actualizar `solana-program` a versión estable más reciente
```toml
solana-program = "1.18.26"  # ← Versión más reciente que corrige estos cfgs
```

---

### 🚫 BLOQUEO #3: Arquitectura Custom vs SPL Token-2022

#### Problema de Diseño Identificado

El programa `solana-rwa` implementa su propio sistema de balances que **VIOLA** los principios de SPL Token-2022:

**Código Actual (INSEGURO):**
```rust
// programs/solana-rwa/src/states/balance.rs
#[account(zero_copy)]
#[repr(C)]
pub struct BalanceAccount {
    pub wallet: Pubkey,
    pub balance: u64,
    pub bump: u8,
    pub _padding: [u8; 7],
}

// programs/solana-rwa/src/states/token_state.rs
#[account(zero_copy)]
#[repr(C)]
pub struct TokenState {
    pub owner: Pubkey,
    pub freeze_authority: Pubkey,
    pub total_supply: u64,
    pub name: [u8; 32],      // ❌ PII on-chain
    pub symbol: [u8; 8],     // ❌ PII on-chain
    pub token_id: [u8; 16],  // ❌ PII on-chain
    pub decimals: u8,
    pub bump: u8,
    pub _padding: [u8; 6],
}
```

#### Violaciones Identificadas

| Violaición | Archivo | Severidad | Descripción |
|------------|---------|-----------|-------------|
| **V0-001** | `states/balance.rs` | 🔴 CRÍTICA | Sistema custom de balances que reinventa token logic |
| **V0-002** | `states/token_state.rs` | 🔴 CRÍTICA | Almacenamiento de PII (name, symbol, token_id) on-chain - GDPR violation |
| **V0-003** | `lib.rs` (instrucciones mint/burn/transfer) | 🔴 CRÍTICA | Lógica custom de transferencias en lugar de CPIs a SPL Token-2022 |
| **V0-004** | `identity-registry/src/states/identity_account.rs` | 🟡 ALTA | Almacena `name`, `identity_data`, `metadata_uri` on-chain |
| **V0-005** | `compliance-hook/src/lib.rs:117` | 🟡 ALTA | Deserialización manual insegura con `try_from_slice` |

#### Análisis de Vulnerabilidad V0-005

**Archivo:** `programs/compliance-hook/src/lib.rs:117`

```rust
// Load sender identity from AccountInfo
let identity_info = &ctx.accounts.sender_identity;
let identity_valid = match crate::oracles::IdentityAccount::try_from_slice(&identity_info.try_borrow_data()?) {
    Ok(identity) => { ... }
    Err(_) => { false }
};
```

**Vulnerabilidad:**  
Este patrón es **INSEGURO** porque:
1. No verifica el `owner` de la account antes de deserializar
2. Un atacante puede pasar cualquier account como `sender_identity`
3. La deserialización manual no valida la estructura completa
4. No hay verificación criptográfica de que la account pertenece al expected program

**Impacto:**  
Un atacante podría pasar una account falsa que deserializa como un `IdentityAccount` válido, bypassando el check de KYC.

**Solución Requerida:**
```rust
// Pattern seguro con Anchor constraints
#[derive(Accounts)]
pub struct ExecuteTransferHook<'info> {
    #[account(
        seeds = [b"identity", registry.key().as_ref(), wallet.key().as_ref()],
        bump,
        owner = identity_registry::ID  // ✅ Verificación explícita de owner
    )]
    pub sender_identity: Account<'info, IdentityAccount>,
}
```

---

## 📊 Matriz de Archivos Críticos

### 🗂️ Archivos a Eliminar (Fase 0)

| Archivo | Acción | Razón | Severidad |
|---------|--------|-------|-----------|
| `solana-rwa/programs/solana-rwa/src/states/balance.rs` | 🗑️ ELIMINAR | Balance custom obsoleto | 🔴 CRÍTICA |
| `solana-rwa/programs/solana-rwa/src/states/token_state.rs` | 🗑️ ELIMINAR | Token state custom obsoleto | 🔴 CRÍTICA |
| `solana-rwa/programs/solana-rwa/src/states/frozen.rs` | ⚠️ REVISAR | Útil si se migra a SPL Token-2022 freeze authority | 🟡 NEUTRA |
| `solana-rwa/programs/solana-rwa/src/states/agent.rs` | ⚠️ REVISAR | Útil para gestión de agentes | 🟡 NEUTRA |
| `solana-rwa/programs/solana-rwa/src/states/supply_info.rs` | ⚠️ REVISAR | Query utilitaria, puede mantenerse | 🟢 BAJA |
| `solana-rwa/programs/identity-registry/src/states/identity_account.rs` | 🗑️ ELIMINAR | Almacena PII on-chain | 🔴 CRÍTICA |
| `solana-rwa/programs/identity-registry/src/lib.rs` (register_identity_with_data) | 🗑️ ELIMINAR | Viola ADR-009 | 🔴 CRÍTICA |

### 🗂️ Archivos a Migrar (Fase 1-3)

| Archivo | Nueva Ubicación | Patrón a Implementar |
|---------|-----------------|----------------------|
| `solana-rwa/src/lib.rs` (mint/burn/transfer) | CPIs a `spl_token_2022::ID` | `anchor_spl::token_2022` |
| `compliance-hook/src/lib.rs` | Implementación `spl-transfer-hook-interface` | `receivehook` con Anchor constraints |
| `identity-registry` | Reemplazar por `identity-verifier` | Merkle Proof verification |

---

## 🧩 Dependencias Problemáticas

### Estado Actual (`solana-rwa/Cargo.toml`)
```toml
[workspace.dependencies]
anchor-lang = "0.30.1"
anchor-spl = "0.30.1"
solana-program = "1.18.18"
spl-token = "4.0.0"
spl-token-2022 = "1.0.0"  # ❌ INCOMPATIBLE
spl-transfer-hook-interface = "0.3"  # ❌ OBSOLETE
```

### Versiones Requistas para Compatibilidad
```toml
[workspace.dependencies]
anchor-lang = "0.30.1"
anchor-spl = "0.30.1"  # ✅ Usa spl-token-2022 v3.0.5 internamente
solana-program = "1.18.26"  # ✅ Corrige unexpected-cfgs
spl-token = "4.0.0"
spl-token-2022 = "3.0.5"  # ✅ Compatible con anchor-spl 0.30.1
spl-transfer-hook-interface = "0.6.5"  # ✅ Compatible con spl-token-2022 3.0.5
spl-associated-token-account = "3.0.2"  # ✅ Para ATAs
```

---

## 🔐 Violaciones de Seguridad y Compliance

### GDPR / ADR-009 Violations

| ID | Descripción | Archivo | PII Almacenada |
|----|-------------|---------|----------------|
| **G0-001** | Almacena name on-chain | `token_state.rs` | name: [u8; 32] |
| **G0-002** | Almacena symbol on-chain | `token_state.rs` | symbol: [u8; 8] |
| **G0-003** | Almacena token_id on-chain | `token_state.rs` | token_id: [u8; 16] |
| **G0-004** | Almacena name on-chain | `identity_account.rs` | name: [u8; 32] |
| **G0-005** | Almacena identity_data on-chain | `identity_account.rs` | identity_data: [u8; 64] |
| **G0-006** | Almacena metadata_uri on-chain | `identity_account.rs` | metadata_uri: [u8; 64] |

**Impacto:** Estos campos violan el principio de **minimización de datos** de GDPR. Solana es una blockchain pública, por lo que cualquier dato almacenado es visible públicamente.

### Solución: Merkle Proof Stateless Identity

En lugar de almacenar PII on-chain:
1. **Cosmos** mantiene el registro completo de identidades
2. **Solana** almacena solo un `MerkleRoot` actualizado por un relayer
3. **Wallets** generan `MerkleProof` para demostrar pertenencia sin revelar PII
4. **Identity Verifier** programa valida proofs sin conocer datos personales

---

## 🧪 Estado de Tests y Coverage

### Programas del Workspace
```
programs/
├── compliance-aggregator     ✅ Compila (warnings no-blocking)
├── compliance-hook          ❌ No compila (depende de spl-token-2022)
├── compliance-oracle        ⚠️  Compila con warnings (unexpected-cfgs)
├── credential-issuer        ❌ No verificado
├── identity-registry        ❌ No compila (depende de spl-token-2022)
├── pyth-mock               ⚠️  Compila con warnings (unexpected-cfgs)
├── reserve-oracle          ✅ Compila (warnings no-blocking)
└── solana-rwa              ❌ No compila (depende de spl-token-2022)
```

### Tests Existente
- `cargo test` no se puede ejecutar debido a errores de compilación
- No hay evidencia de test coverage en las fases 0-3 del roadmap

---

## 📋 Criterios de Aceptación Actual vs Roadmap

### Fase 0: Demolición y Limpieza

| Criterio del Roadmap | Estado Actual | Bloqueo |
|---------------------|---------------|---------|
| `cargo build --workspace` sin errors | ❌ **NO CUMPLE** | `spl-token-2022` version conflict |
| Cero referencias a `BalanceAccount`, `TokenState` | ⚠️ 6 referencias | Debe eliminarse completamente |
| `cargo clippy --workspace -- -D warnings` pasa | ❌ **NO CUMPLE** | 20+ errors de `unexpected-cfgs` |

### Fase 1: Token Manager (SPL Token-2022)

| Criterio del Roadmap | Estado Actual | Bloqueo |
|---------------------|---------------|---------|
| Compila con `spl-token-2022` | ❌ **NO CUMPLE** | Depencia incompatible |
| CPIs a `spl_token_2022::ID` | ❌ **NO CUMPLE** | Lógica custom implementada |
| Prueba de integración TransferHook | ❌ NO EXISTE | Sin tests de integración |

### Fase 2: Merkle Proof Identity

| Criterio del Roadmap | Estado Actual | Bloqueo |
|---------------------|---------------|---------|
| Programa `identity-verifier` | ❌ NO EXISTE | Programa `identity-registry` obsoleto |
| Verificación Merkle Proof | ❌ NO EXISTE | Implementación manual insecure |
| Cero PII on-chain | ❌ **VIOLACIÓN GRAVE** | 6 campos de PII almacenados |

---

## 🎯 Plan de Implementación Jerárquica

El plan sigue un orden de implementación dependiente donde cada fase habilita la siguiente:

### **Fase 0 → Fase 1 → Fase 2 → Fase 3 → Fase 4 → Fase 5**

**Dependencias Críticas:**
- Fase 0 debe completarse para que el workspace compile
- Fase 1 habilita la migración de balances custom a SPL Token-2022
- Fase 2 elimina PII on-chain (habilitada por Fase 0)
- Fase 3 implementa hook seguro (depende de Fase 1 y 2)
- Fase 4 actualiza UI (depende de Fase 1-3)
- Fase 5 valida todo el sistema

---

## 📌 Notas de Implementación

### Orden de Ejecución Recomendado

1. **Primero:** Fix de dependencias (Fase 0 - parte 1)
   - Permite verificar que el workspace compila
   - Habilita testing incremental

2. **Luego:** Eliminación de código custom (Fase 0 - parte 2)
   - BalanceAccount, TokenState, PII fields
   - Validar que no hay referencias rotas

3. **Después:** Implementación de SPL Token-2022 (Fase 1)
   - CPIs a spl_token_2022
   - Initial de mint con TransferHook extension

4. **Siguiente:** Identity Verifier con Merkle Proof (Fase 2)
   - Reemplazo de identity-registry
   - Validación de proofs

5. **Luego:** Compliance Hook seguro (Fase 3)
   - spl-transfer-hook-interface
   - Anchor constraints para prevenir account substitution

6. **Final:** Refactorización Frontend + Testing (Fase 4-5)

---

## 🔧 Herramientas de Validación

### Comandos para Verificar Cada Fase

```bash
# Fase 0: Limpieza
cargo clean
cargo check --workspace  # Debe pasar sin errors
cargo clippy --workspace -- -D warnings  # Debe pasar sin errors

# Fase 1: Token Manager
cargo build-bpf --package solana-rwa  # CPIs a spl_token_2022
cargo test --package solana-rwa  # Tests unitarios

# Fase 2: Merkle Proof
cargo build-bpf --package identity-verifier
cargo test --package identity-verifier

# Fase 3: Compliance Hook
cargo build-bpf --package compliance-hook
cargo test --package compliance-hook -- --test-threads=1

# Fase 4: Frontend
cd web && pnpm install && pnpm build  # Debe compilar sin errors TS

# Fase 5: Integration Tests
cargo test --package solana-rwa -- --test-threads=1  # solana-program-test
```

---

## 🚦 Métricas de Progreso Esperadas

| Fase | Duración Estimada | Bloques Resueltos | Tests PASSED | Coverage Objetivo |
|------|-------------------|-------------------|--------------|-------------------|
| 0 | 2 días | 3/3 | 0/0 | 0% |
| 1 | 5 días | 3/3 | 10+ | 70% |
| 2 | 4 días | 3/3 | 15+ | 75% |
| 3 | 5 días | 3/3 | 20+ | 80% |
| 4 | 5 días | 3/3 | 25+ | 85% |
| 5 | 4 días | 3/3 | 50+ | 85% |

---

## ⚠️ Alertas de Riesgo

### Riesgo Alto (Bloqueantes)
1. **R1-001:** Versiones incompatibles de spl-token-2022 impiden compilación
2. **R1-002:** PII on-chain viola compliance GDPR/ADR-009
3. **R1-003:** Deserialización manual insecure en compliance-hook

### Riesgo Medio (No Bloqueantes)
1. **R2-001:** Warnings de clippy en pyth-mock y compliance-oracle
2. **R2-002:** Falta de tests de integración para transferHook
3. **R2-003:** Documentación incompleta de API

### Riesgo Bajo
1. **R3-001:** Coverage de tests < 85% en implementación inicial
2. **R3-002:** Optimización de Compute Units por medir

---

## ✅ Checklist Pre-Implementación

- [x] Auditoría completada
- [x] Bloqueos críticos identificados
- [x] Plan de implementación estructurado
- [ ] Branch de refactor creada: `refactor/spl-token-2022-merkle-identity`
- [ ] Backup de estado actual realizado
- [ ] Dependencias actualizadas en Cargo.toml
- [ ] Pruebas de compilación iniciales ejecutadas

---

**Próximos Pasos:** Iniciar implementación desde Fase 0, siguiendo el orden jerárquico definido.
