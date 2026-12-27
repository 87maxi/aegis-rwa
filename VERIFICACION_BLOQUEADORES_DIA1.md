# 📋 VERIFICACIÓN DE BLOQUEADORES - Día 1 (27/12/2026)

**Fecha:** 27 de Diciembre de 2026  
**Hora:** 10:16 -03  
**Estado:** E0283/E0432 persistentes - INICIANDO MONitoreo  
**Timeframe para Downgrade:** 2 semanas desde hoy (hasta 10/01/2027)

---

## 🔴 VERIFICACIÓN ACTUAL DE BLOQUEADORES

### E0283 - spl-token-2022 v3.0.5 ❌ CONFIRMADO

**Verificación:**
```bash
cargo check --package token-manager
```

**Error:**
```
error[E0283]: type annotations needed
   --> /home/maxi/.cargo/registry/src/.../spl-token-2022-3.0.5/src/extension/transfer_fee/mod.rs:139:51
    |
139 |         if epoch >= self.newer_transfer_fee.epoch.into() {
    |                  --                               ^^^^
    |
    = note: multiple `impl`s satisfying `u64: PartialOrd<_>` found
            in `core`, `wasm_bindgen`
```

**Estado:** ❌ PERSISTENTE  
**Impacto:** Bloquea token-manager, solana-rwa, compliance-hook-refactor  
**Versiones testeadas sin éxito:**
- 1.89.0
- nightly-2025-02-20
- nightly-2025-01-20
- nightly-2025-01-15

**Acciones intentadas:**
- ✅ Cargo clean/update
- ✅ Docker builds
- ✅ Downgrade ctutils (0.4.9 → 0.4.0)
- ✅ Varios nightly versions

---

### E0432 - anchor-lang v0.30.3 ❌ CONFIRMADO

**Verificación:**
```bash
cargo check --package identity-verifier
```

**Error:**
```
error[E0432]: unresolved import `crate`
  --> programs/identity-verifier/src/lib.rs:49:1
   |
49 | #[program]
   | ^^^^^^^^^^
   | |
   | unresolved import

error[E0599]: no variant named `UpdateTooFrequent` found
error[E0599]: no variant named `ProofTooLong` found
error[E0599]: no variant named `EmptyProof` found
```

**Estado:** ❌ PERSISTENTE  
**Impacto:** Bloquea identity-verifier, compliance-hook-refactor  
**Actiones intentadas:**
- ✅ Simplificar código antes de #[program]
- ✅ use super::* inside #[program]
- ✅ Explicit crate:: imports

---

## 📅 PLAN DE MONITOREO

### Semana 1 (27/12/2026 - 03/01/2027)
**Objetivo:** Monitoreo activo de releases

**Fuentes a monitorear:**
1. **spl-token-2022 releases:**
   - URL: https://github.com/solana-labs/solana-program-library/releases
   - Search: "spl-token-2022"
   - Issue track: https://github.com/solana-labs/solana-program-library/issues?q=is%3Aissue+is%3Aopen+label%3A%22bug%22

2. **anchor-lang releases:**
   - URL: https://github.com/coral-xyz/anchor/releases
   - Search: "anchor-lang"
   - Issue track: https://github.com/coral-xyz/anchor/issues?q=is%3Aissue+is%3Aopen+label%3Abug

**Checklist semanal:**
- [ ] Revisar releases de spl-token-2022
- [ ] Revisar releases de anchor-lang
- [ ] Verificar si E0283 fue reportado en issues
- [ ] Verificar si E0432 fue reportado en issues
- [ ] Documentar cualquier fix disponible

---

### Semana 2 (04/01/2027 - 10/01/2027)
**Objetivo:** Decisión sobre downgrade

**Checkpoint (07/01/2027):**
- Si NO hay fixes: Evaluar downgrade de Rust
- Si hay fixes: Probar inmediatamente

**Checkpoint final (10/01/2027):**
- Si sigue sin fix → Implementar Option 2 (Downgrade)
- Si hay fix → Actualizar y continuar

---

## 🎯 CRITERIOS DE ESCALACIÓN A DOWNGRADE

**Trigger para downgrade de Rust 1.78/Edition 2021:**

1. **E0283 persiste 2 semanas sin fix** ✅ (día 14: 10/01/2027)
2. **Impacto en timeline:**
   - Fase 4 (Frontend Migration): Bloqueada
   - Fase 5 (Testing & Deployment): Bloqueada
   - Deployment a devnet: Imposible

3. **Costo-beneficio:**
   - Downgrade: ~3-5 días de trabajo
   - Esperar fix: Incierto, posible indefinitely

---

## 📊 OPCIÓN 2: DOWNGRADE DE RUST (Planificada)

### Cambios Requeridos

#### 1. rust-toolchain.toml
```toml
[toolchain]
channel = "1.78"  # Anterior: nightly-2025-01-20
components = ["rustfmt", "clippy"]
profile = "minimal"
```

#### 2. Cargo.toml (workspace)
```toml
[workspace.package]
edition = "2021"  # Anterior: "2024"
```

#### 3. Cargo.toml (token-manager)
```toml
[dependencies]
spl-token-2022 = "2.3.0"  # Anterior: "3.0.5" (compatible con Edition 2021)
```

#### 4. Cargo.toml (identity-verifier)
```toml
[dependencies]
anchor-lang = "0.29.0"  # Anterior: "0.30.3" (versión estable con Edition 2021)
```

### Impacto del Downgrade

| Aspecto | Edition 2024 | Edition 2021 | Impacto |
|---------|--------------|--------------|---------|
| **spl-token-2022** | v3.0.5 (bug) | v2.3.0 (estable) | ✅ Resuelve E0283 |
| **anchor-lang** | v0.30.3 (bug) | v0.29.0 (estable) | ✅ Resuelve E0432 |
| **Features Rust** | Nuevas features | Features anteriores | ⚠️ Pérdida mínima |
| **Compatibilidad** | ⚠️ Inestable | ✅ Probatia | ✅ Mejora |
| **Testeo requerido** | N/A | Todo el código | ⚠️ 1-2 días |

### Plan de Implementación del Downgrade

**Día 1 (10/01/2027):**
1. [ ] Crear branch `feature/rust-downgrade`
2. [ ] Actualizar rust-toolchain.toml a 1.78
3. [ ] Actualizar edition a "2021"
4. [ ] Downgrade spl-token-2022 a 2.3.0
5. [ ] Downgrade anchor-lang a 0.29.0
6. [ ] cargo check --workspace

**Día 2 (11/01/2027):**
1. [ ] Fix any compilation errors
2. [ ] cargo build-bpf --all
3. [ ] cargo test --workspace (unit tests)
4. [ ] Verify program functionality

**Día 3 (12/01/2027):**
1. [ ] cargo test --workspace (integration tests)
2. [ ] Verify all features work
3. [ ] Update documentation
4. [ ] Merge to main

---

## 📝 REGISTRO DE VERIFICACIONES

| Fecha | E0283 | E0432 | Releases check | Notes |
|-------|-------|-------|----------------|-------|
| 27/12/2026 | ❌ | ❌ | N/A | Día 1 - Iniciando monitoreo |
| 28/12/2026 | ❓ | ❓ | Pendiente | Día 2 |
| 29/12/2026 | ❓ | ❓ | Pendiente | Día 3 |
| 30/12/2026 | ❓ | ❓ | Pendiente | Día 4 |
| 31/12/2026 | ❓ | ❓ | Pendiente | Día 5 |
| 01/01/2027 | ❓ | ❓ | Pendiente | Día 6 |
| 02/01/2027 | ❓ | ❓ | Pendiente | Día 7 |
| 03/01/2027 | ❓ | ❓ | Pendiente | Fin Semana 1 - Evaluar |
| 04/01/2027 | ❓ | ❓ | Pendiente | Semana 2 comienza |
| 05/01/2027 | ❓ | ❓ | Pendiente | Día 9 |
| 06/01/2027 | ❓ | ❓ | Pendiente | Día 10 |
| 07/01/2027 | ❓ | ❓ | Pendiente | Mid-checkpoint - Decidir |
| 08/01/2027 | ❓ | ❓ | Pendiente | Día 12 |
| 09/01/2027 | ❓ | ❓ | Pendiente | Día 13 |
| 10/01/2027 | ❓ | ❓ | Pendiente | Fin Semana 2 - Implementar downgrade si aplica |

---

## ✅ ACCIONES COMPLETADAS (Día 1)

- [x] Verificación de E0283 - Confirmado persistente
- [x] Verificación de E0432 - Confirmado persistente
- [x] Documentación de errores actual
- [x] Plan de monitoreo establecido
- [x] Plan de downgrade preparado

---

## 📞 RECURSOS PARA MONITOREO

### spl-token-2022
- Releases: https://github.com/solana-labs/solana-program-library/releases
- Issues: https://github.com/solana-labs/solana-program-library/issues
- Search query: `is:issue is:open label:bug spl-token-2022`

### anchor-lang
- Releases: https://github.com/coral-xyz/anchor/releases
- Issues: https://github.com/coral-xyz/anchor/issues
- Search query: `is:issue is:open label:bug`

---

## 🎯 PRÓXIMA VERIFICACIÓN

**Fecha:** 28/12/2026 (Día 2)  
**Acciones:**
1. Revisar releases de spl-token-2022 y anchor-lang
2. Actualizar este documento con resultados
3. Documentar cualquier nuevo issue/finds

---

**Estado inicial:** 0/2 bloqueadores resueltos  
**Fecha límite para downgrade:** 10/01/2027 (14 días desde hoy)  
**Próxima actualización:** 28/12/2026
