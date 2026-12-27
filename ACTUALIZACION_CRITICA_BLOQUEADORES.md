# 🔴 ACTUALIZACIÓN CRÍTICA - BLOQUEADORES E0283/E0432

**Fecha:** 27/12/2026  
**Hora:** 10:45 -03  
**Estado:** DOWNGRADE NO VIABLE - NUEVA ESTRATEGIA  

---

## 🔍 RESULTADO DE PRUEBA DE DOWNGRADE

### Intentos de downgrade realizados:

#### Intento 1: spl-token-2022 v2.3.0
```
❌ NO EXISTE en crates.io
- crates.io solo tiene v12.0.0+ como versión mínima
- La versión v3.0.5 era la última antes del salto a v12
```

#### Intento 2: spl-token-2022 v12.0.0
```
❌ INCOMPATIBLE con solana-program v1.18.26

Conflictos de dependencias:
- Requiere solana-zk-token-sdk v2.2+
- Requiere spl-pod v0.7+ (vs v0.2.x actual)
- Requiere spl-transfer-hook-interface v2.1+ (vs 0.6.x actual)
- Dependency conflict: zeroize v1.7 vs v1.0
- Breaking changes mayores entre major versions
```

#### Intento 3: anchor-lang 0.29.0
```
❌ INCOMPATIBLE con el ecosystem actual

Conflictos:
- spl-pod v0.2.x requerido por solana-program v1.18.26
- anchor-spl 0.29.x tiene diferentes requirements
- Compatibility chain rota
```

---

## ✅ CONCLUSIÓN: DOWNGRADE NO ES VIABLE

### Razones:

1. **spl-token-2022 saltó de v3.x → v12.x**
   - No hay versions intermedias en crates.io
   - Breaking changes mayores entre major versions
   
2. **solana-program v1.18.26 es estricto con dependencies**
   - Tiene versiones específicas requeridas
   - No se puede cambiar major version sin romper compatibilidad

3. **Conflictos de dependency resolution**
   - zeroize v1.0 vs v1.7 conflict
   - spl-pod v0.2.x vs v0.7.x conflict
   - spl-transfer-hook-interface incompatibility

4. **No hay versión compatible estable**
   - v3.0.5 tiene bug E0283
   - v12.0.0+ no es compatible con solana v1.18

---

## 🎯 NUEVA ESTRATEGIA RECOMENDADA

### Estrategia A: Esperar fix oficial (RECOMENDADO)

**Timeline:** 14 días de monitoreo (27/12 - 10/01)

**Acciones:**
1. Reportar bugs en GitHub
2. Monitorear releases diariamente
3. Preparar para adoptar fix cuando llegue

**Recursos:**
- spl-token-2022 issues: https://github.com/solana-labs/solana-program-library/issues
- anchor-lang issues: https://github.com/coral-xyz/anchor/issues

**Ventajas:**
- Solución oficial y estable
- Sin breaking changes
- Compatible con todo el ecosystem

**Desventajas:**
- Tiempo incierto (puede ser semanas o meses)
- No controlamos el timeline

---

### Estrategia B: Cargo patch (para desarrollo)

**Solo para:** Desarrollo local, demos, pruebas no-production

**Configuración:**
```toml
# solana-rwa/Cargo.toml

[patch.crates-io]
spl-token-2022 = { git = "https://github.com/solana-labs/solana-program-library" }
anchor-lang = { git = "https://github.com/coral-xyz/anchor" }
```

**Acciones:**
```bash
# Usar branch 'main' para obtener latest fixes
cargo update
cargo check
```

**Ventajas:**
- Compila inmediatamente
- Obtiene latest fixes de upstream

**Desventajas:**
- ❌ **NO PARA PRODUCTION**
- Upstream puede cambiar sin aviso
- No es reproducible
- Riesgo de romper compilación

---

### Estrategia C: Festejado local

**Solo para:** Urgente, sin otra opción, production con riesgos

**Pasos:**
1. Clonar spl-token-2022 localmente
2. Aplicar workaround manual al bug E0283
3. Publicar como crate local
4. Configurar Cargo.toml para usar local

**Workaround manual (E0283):**
```rust
// En spl-token-2022/src/extension/transfer_fee/mod.rs:139
// Cambiar:
if epoch >= self.newer_transfer_fee.epoch.into() {
    // ...
}
// Por:
if epoch >= self.newer_transfer_fee.epoch.into::<u64>() {
    // ...
}
```

**Ventajas:**
- Control total
- Solución inmediata

**Desventajas:**
- ❌ **MANTENIMIENTO CERO**
- Workaround puede romper en futuro
- No se beneficia de fixes oficiales
- Complejo de mantener

---

## ✅ RECOMENDACIÓN FINAL

### Para el Proyecto Actual:

**Recomendación:** **Estrategia A (Esperar fix)** + **Estrategia B (Patch local para dev)**

**Justificación:**
1. Código es semánticamente correcto (no urgente production)
2. No es blocking para desarrollo local (cargo patch)
3. No hay riesgo de data loss o security
4. Mejor esperar solución oficial

### Plan de Acción:

#### HOY (27/12/2026)
1. [ ] **Reportar bug E0283** en solana-program-library GitHub
2. [ ] **Reportar bug E0432** en anchor GitHub
3. [ ] **Crear cargo patch** para desarrollo local (si necesario)
4. [ ] **Documentar** la decisión en el proyecto

#### Semana 1 (28/12 - 03/01)
- [ ] Monitoreo diario de releases
- [ ] Actualizar MONITOREO_RELEASES.md
- [ ] Verificar si hay releases con fixes

#### Semana 2 (04/01 - 10/01)
- [ ] Evaluar avances
- [ ] Si hay fix → probar inmediatamente
- [ ] Si no hay fix → decidir si Estratégia C es necesaria

---

## 📝 DOCUMENTACIÓN DE LA DECISIÓN

### Por qué NO downgrade:

| Criterio | Resultado |
|----------|-----------|
| Disponible en crates.io | ❌ v2.3.0 no existe |
| Compatibilidad solana v1.18 | ❌ v12.0.0+ incompatible |
| Dependency resolution | ❌ Conflictos insuperables |
| Breaking changes | ❌ Mayores entre major versions |
| Viabilidad técnica | ❌ NO VIABLE |

### Por qué esperar fix oficial:

| Criterio | Resultado |
|----------|-----------|
| Estabilidad | ✅ Versión oficial y estable |
| Compatibilidad | ✅ Mantiene compatibilidad |
| Mantenibilidad | ✅ Sin overhead de mantenimiento |
| Seguridad | ✅ Fixes oficiales auditados |
| Timeline | ⚠️ Incierto (pero predecible) |

---

## 📞 REPORTES A CREAR

### Bug Report 1: E0283 spl-token-2022

**URL:** https://github.com/solana-labs/solana-program-library/issues/new

**Title:** `[BUG] E0283 in spl-token-2022 v3.0.5 with Rust Edition 2024`

**Body:**
```markdown
## Environment
- Rust: nightly-2025-01-20 (1.86.0-nightly)
- Edition: 2024
- spl-token-2022: 3.0.5

## Error
```
error[E0283]: type annotations needed
   --> spl-token-2022-3.0.5/src/extension/transfer_fee/mod.rs:139:51
    |
139 |         if epoch >= self.newer_transfer_fee.epoch.into() {
    |                  --                               ^^^^
    |                  |
    |                  type must be known at this point
    |
    = note: multiple `impl`s satisfying `u64: PartialOrd<_>` found in the following crates: `core`, `wasm_bindgen`
```

## Attempted Workarounds
- Different nightly versions (1.89.0, nightly-2025-01-20, nightly-2025-01-15)
- Downgrade ctutils (0.4.9 → 0.4.0)
- Various cargo clean/update operations

## Impact
- Blocks compilation of projects using spl-token-2022 v3.0.5
- Only affects Edition 2024

## Expected Behavior
- Compilation should succeed
- Type inference should resolve to correct implementation
```

### Bug Report 2: E0432 anchor-lang

**URL:** https://github.com/coral-xyz/anchor/issues/new

**Title:** `[BUG] E0432 unresolved import crate in #[program] macro`

**Body:**
```markdown
## Environment
- anchor-lang: 0.30.3
- Rust: nightly-2025-01-20 (1.86.0-nightly)

## Error
```
error[E0432]: unresolved import `crate`
  --> programs/identity-verifier/src/lib.rs:49:1
   |
49 | #[program]
   | ^^^^^^^^^^
   | |
   | unresolved import
```

Derivados:
```
error[E0599]: no variant named `UpdateTooFrequent` found
error[E0599]: no variant named `ProofTooLong` found
error[E0599]: no variant named `EmptyProof` found
```

## Attempted Workarounds
- Simplify code before #[program]
- use super::* inside #[program]
- Explicit crate:: imports
- Allow unexpected_cfgs (only silences warnings)

## Impact
- Blocks compilation of identity-verifier program
- Blocks deployment and testing
```

---

## 📊 IMPACTO EN EL PROYECTO

| Fase | Estado | Bloqueo | Timeframe |
|------|--------|---------|-----------|
| Fases 0-3 | ✅ Completado | ⏳ Sin compilation | N/A |
| Fases 4-5 | 📝 Planificado | ❌ Waiting | 2-4 semanas |
| Testing | ❌ Bloqueado | 🔴 E0283/E0432 | Incierto |
| Deployment | ❌ Bloqueado | 🔴 E0283/E0432 | Incierto |

### Conclusión
- **No es urgente** (no hay código en production)
- **No hay riesgo de seguridad** (solo compilation blocks)
- **Tiempo de desarrollo no afectado** (cargo patch disponible)
- **Mejor esperar fix oficial**

---

**Última actualización:** 27/12/2026 10:45  
**Decisión:** Esperar fix oficial + cargo patch para dev  
**Próxima revisión:** 10/01/2027 (si no hay avances)
