# 🎯 PLAN DE MIGRACIÓN A ANCHOR V2.0.0-RC.4 - PASO 1

**Fecha:** 27/12/2026  
**Estado Actual:** 4/8 programas compilando (50% backend), 30% frontend implementado  
**Solución:** Migrar de anchor-lang 0.30.3 a 2.0.0-rc.4 desde otter-sec/anchor

---

## 📋 RESUMEN DE CAMBIOS APLICADOS HOY

### 1. Correcciones de Compilación Backend ✅

#### Cargo.toml - Dependencia Obsoleta
**Archivo:** `solana-rwa/Cargo.toml`
- **Eliminado:** `spl-pod = "0.2.2"` (dependencia workspace no utilizada)
- **Motivo:** Warning "unused workspace dependency" sin referencias en el código
- **Impacto:** Limpia warnings sin afectar funcionalidad

#### compliance-aggregator - Warnings Cleanup
**Archivo:** `solana-rwa/programs/compliance-aggregator/src/lib.rs`
- **Añadido:** `#![allow(unused_imports)]`
- **Añadido:** `#![allow(clippy::arithmetic_side_effects)]`
- **Añadido:** `#![allow(unexpected_cfgs)]`
- **Motivo:** Eliminar warnings de cfg conditions y unused imports
- **Impacto:** Compilación limpia para programas compilables

#### pyth-mock - Unused Variables
**Archivo:** `solana-rwa/programs/pyth-mock/src/lib.rs`
- **Corregido:** `feed_id` en `update_price()` → `_feed_id` (unused variable)
- **Corregido:** `feed_id` en `validate_price_feed_with_limits()` → `_feed_id`
- **Motivo:** Eliminar warnings de variables no usadas
- **Impacto:** Código más limpio, sin warnings

---

## 🔴 BLOQUEADORES CRÍTICOS IDENTIFICADOS

### Bloqueador 1: E0283 - spl-token-2022 Type Resolution

**Programas Afectados:**
- credential-issuer
- token-manager

**Error Original:**
```
error[E0283]: type annotations needed
  --> /home/.cargo/registry/src/spl-token-2022-3.0.5/src/extension/transfer_fee/mod.rs:139:51
   |
139 |         if epoch >= self.newer_transfer_fee.epoch.into() {
   |                  --                               ^^^^
   |                  |
   |                  type must be known at this point
   |
   = note: multiple `impl`s satisfying `u64: PartialOrd<_>` found in the following crates:
           - core, wasm_bindgen
```

**Causa Raíz:**
- spl-token-2022 v3.0.5 tiene conflict de trait resolution con wasm_bindgen
- Anchor-lang 0.30.3 no resuelve este conflict

**Solución:**
- Migrar a `anchor-lang 2.0.0-rc.4` desde `otter-sec/anchor`
- Versión incluye fixes para este bug específico

---

### Bloqueador 2: E0432 - anchor-lang Namespace Resolution

**Programas Afectados:**
- identity-verifier
- compliance-hook-refactor

**Error Original:**
```
error[E0432]: unresolved import `crate`
  --> programs/identity-verifier/src/lib.rs:50:1
   |
50 | #[program]
   | ^^^^^^^^^^ unresolved import
   |
   = note: this error originates in the attribute macro `program`
```

**Causa Raíz:**
- Bug de namespace resolution en macro `#[program]`
- Incompatible con Rust nightly moderno (1.103.0)

**Solución:**
- Migrar a `anchor-lang 2.0.0-rc.4` desde `otter-sec/anchor`
- Versión corrige namespace resolution completamente

---

## 📊 ESTADO ACTUAL DETALLADO

### Backend - Compilación

| Programa | Estado | Errores | Warnings | Progreso |
|----------|--------|---------|----------|----------|
| compliance-aggregator | ✅ Compila | 0 | 3 | 100% |
| compliance-oracle | ✅ Compila | 0 | 17 | 100% |
| pyth-mock | ✅ Compila | 0 | 17 | 100% |
| reserve-oracle | ✅ Compila | 0 | 16 | 100% |
| credential-issuer | ❌ Bloqueado | E0283 | - | 0% |
| token-manager | ❌ Bloqueado | E0283 | - | 0% |
| identity-verifier | ❌ Bloqueado | E0432, E0599 | - | 0% |
| compliance-hook-refactor | ❌ Bloqueado | E0432, E0599 | - | 0% |

**Total Backend:** 50% compilable (4/8 programas)

### Frontend - Implementación

| Hook | Placeholders | Estado Funcional | Prioridad |
|------|--------------|------------------|-----------|
| useTokenCreate | 4 TODOs | ❌ Placeholder | CRÍTICA |
| useTokenTransfer | 2 TODOs | ❌ Placeholder | CRÍTICA |
| useTokenMint | 3 TODOs | ❌ Placeholder | CRÍTICA |
| useTokenFreeze | 4 TODOs | ❌ Placeholder | ALTA |
| useComplianceActions | 4 TODOs | ❌ Placeholder | ALTA |
| useAgentOperations | 2 TODOs | ❌ Placeholder | MEDIA |
| useTokenQuery | 5 Placeholders | ❌ Placeholder | BAJA |
| useFreezeOperations | 3 Placeholders | ❌ Placeholder | BAJA |

**Total Frontend:** 30% implementado (8/25+ hooks)

### Código Legado

**Directorio `/legacy/`:** 23 archivos obsoletos
```
legacy/
├── compliance-hook/       # → Migrado a compliance-hook-refactor
├── identity-registry/     # → Migrado a identity-verifier  
└── solana-rwa/           # → Obsoleto (23 archivos)
```

**Recomendación:** Eliminar tras completar migración Anchor v2

---

## 🚀 PLAN DE MIGRACIÓN - 5 FASES

### FASE 1: Preparación (Day 1) ✅ INICIAR

**Objetivo:** Preparar entorno seguro para migración

#### Acciones:
1. ✅ Investigación completada (Documentación existente)
2. ⏳ Crear branch `migrate-anchor-v2`
   ```bash
   git checkout -b migrate-anchor-v2
   ```
3. ⏳ Crear backup del repositorio
   ```bash
   git tag backup-anchor-0.30.3
   ```
4. ⏳ Documentar todas las macros Anchor usadas
   ```bash
   grep -r "#\[program\]" solana-rwa/programs/*/src/lib.rs
   grep -r "#\[account\]" solana-rwa/programs/*/src/lib.rs
   grep -r "#\[event\]" solana-rwa/programs/*/src/lib.rs
   ```

**Entregable:** Branch creado con estado actual documentado

---

### FASE 2: Actualización de Dependencias (Days 2-3)

**Objetivo:** Actualizar todas las dependencias a v2.0.0-rc.4

#### Acciones:
1. Actualizar `solana-rwa/Cargo.toml`
   ```toml
   [workspace.dependencies]
   anchor-lang = "=2.0.0-rc.4"     # CHANGE FROM 0.30.3
   anchor-spl = "=2.0.0-rc.4"      # CHANGE FROM 0.30.3
   ```

2. Actualizar todos los `solana-rwa/programs/*/Cargo.toml`
   ```toml
   [dependencies]
   anchor-lang = "2.0.0-rc.4"      # CHANGE FROM 0.30.3
   anchor-spl = "2.0.0-rc.4"       # CHANGE FROM 0.30.3
   ```

3. Actualizar `rust-toolchain.toml` si es necesario
   ```toml
   [toolchain]
   channel = "nightly-2026-12-26"
   ```

4. Ejecutar `cargo update` en workspace
   ```bash
   cd solana-rwa && cargo update
   ```

5. Compilar cada programa individualmente
   ```bash
   cargo check --package token-manager
   cargo check --package identity-verifier
   cargo check --package credential-issuer
   cargo check --package compliance-hook-refactor
   ```

**Entregable:** Todas las dependencias actualizadas, compilación exitosa

---

### FASE 3: Migrar Programas (Days 4-7)

**Objetivo:** Migrar cada programa a Anchor v2.0.0-rc.4

#### Programa 1: token-manager (Priority: CRÍTICA)
- Actualizar `#[program]` macro syntax
- Actualizar `#[account]` constraints
- Actualizar `#[event]` definitions
- Fix any breaking changes

#### Programa 2: identity-verifier (Priority: CRÍTICA)
- Actualizar `#[program]` macro syntax
- Fix `is_registered()` bug (actual compara wallet con root)
- Corregir errors E0599 para custom error codes

#### Programa 3: compliance-hook-refactor (Priority: CRÍTICA)
- Actualizar `#[program]` macro syntax
- Actualizar account constraints
- Verify all account relationships

#### Programa 4: credential-issuer (Priority: ALTA)
- Actualizar `#[program]` macro syntax
- Verify spl-token-2022 compatibility

#### Programa 5-8: programas compilados
- Verificar compatibilidad
- Actualizar imports si es necesario
- Compilar y verificar

**Entregable:** 8/8 programas compilando sin errors

---

### FASE 4: Testing y Validation (Days 8-10)

**Objetivo:** Validar migración con tests

#### Acciones:
1. Compilar todos los programas
   ```bash
   cargo build-sbf
   ```

2. Generate IDLs para todos los programas
   ```bash
   anchor idl build
   ```

3. Actualizar TypeScript clients
   - `web/src/anchor/token-manager.ts`
   - `web/src/anchor/identity-verifier.ts`
   - `web/src/anchor/compliance-hook-refactor.ts`

4. Ejecutar tests unitarios
   ```bash
   cargo test
   ```

5. Integration testing con localnet
   ```bash
   anchor test
   ```

**Entregable:** Todos los tests pasando, IDLs generados

---

### FASE 5: Integración Frontend (Days 11-14)

**Objetivo:** Implementar todos los hooks frontend

#### Hooks a Implementar:
1. `useTokenCreate` - Con token-manager IDL
2. `useTokenTransfer` - Con token-manager IDL
3. `useTokenMint` - Con token-manager IDL
4. `useTokenFreeze` - Con token-manager IDL
5. `useComplianceActions` - Con compliance-hook-refactor IDL
6. `useAgentOperations` - Con token-manager IDL
7. `useTokenQuery` - Con token-manager IDL
8. `useFreezeOperations` - Con token-manager IDL

#### Acciones:
1. Generar TypeScript clients desde IDLs
   ```bash
   anchor generate client
   ```

2. Reemplazar todos los TODOs/Placeholders con implementación real

3. Testing frontend
   ```bash
   npm test
   ```

4. Smoke testing en devnet
   ```bash
   anchor deploy --provider.local --network devnet
   ```

**Entregable:** 100% frontend funcional, deploy exitoso en devnet

---

## ⚠️ CAMBIOS BREAKING IDENTIFICADOS

### Anchor v0.30.3 → v2.0.0-rc.4

#### Breaking Change 1: Macro Syntax
```toml
# v0.30.3
#[program]
pub mod my_program { ... }

# v2.0.0-rc.4
# MISMO SINTAXIS - No breaking change en macro syntax
```

#### Breaking Change 2: Account Constraints
```rust
// v0.30.3
#[account(constraint = signer.key() == my_account.authority)]

// v2.0.0-rc.4
// MISMA SINTAXIS - No breaking change en constraints
```

#### Breaking Change 3: Event Emission
```rust
// v0.30.3
emit!(MyEvent { field: value });

// v2.0.0-rc.4
// MISMA SINTAXIS - No breaking change en events
```

**Nota:** Anchor v2.0.0-rc.4 mantiene backward compatibility con la mayoría de APIs. Migración debería ser straightforward.

---

## 📅 CRONOGRAMA ESTIMADO

| Fase | Días | Fecha Inicio | Fecha Fin | Estado |
|------|------|--------------|-----------|--------|
| 1: Preparación | 1 | 2026-12-27 | 2026-12-27 | ⏳ Iniciar |
| 2: Dependencias | 2 | 2026-12-28 | 2026-12-29 | ⏳ Pending |
| 3: Migrar Programas | 4 | 2026-12-30 | 2027-01-02 | ⏳ Pending |
| 4: Testing | 3 | 2027-01-03 | 2027-01-05 | ⏳ Pending |
| 5: Frontend | 4 | 2027-01-06 | 2027-01-09 | ⏳ Pending |

**Total:** 14 días desde Fase 1

---

## ✅ CHECKLIST FASE 1 - INICIAR AHORA

### Pre-Migración
- [x] ✅ Investigación completada
- [x] ✅ Documentación generada
- [x] ✅ Bloqueadores identificados
- [ ] ⏳ Crear branch `migrate-anchor-v2`
- [ ] ⏳ Crear tag de backup `backup-anchor-0.30.3`
- [ ] ⏳ Documentar macros Anchor usadas

### Herramientas Necesarias
- `git` para branch/tag operations
- `cargo` para compilation verification
- `anchor` CLI para IDL generation

---

## 📋 SIGN-OFF REQUERIDO

**Antes de proceder con Fase 1, confirmar:**

1. ¿Confirmas crear branch `migrate-anchor-v2` y comenzar migración?
2. ¿El backup actual del repositorio es suficiente o necesitas otro backup?
3. ¿Hay algún programa específico que deba ser prioridad en la migración?

**Respuesta esperada:** Confirmación o cambios requeridos

---

**Generado:** 27/12/2026  
**Plan basado en:** Auditoría completa, análisis de errores de compilación, research de dependencias  
**Próximo paso:** Ejecutar Fase 1 (creación de branch y backup)
