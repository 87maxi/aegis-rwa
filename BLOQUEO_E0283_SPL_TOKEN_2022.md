# 🚨 BLOQUEO CRÍTICO DOCUMENTADO: Error E0283 en spl-token-2022

**Fecha:** 27/12/2026  
**Estado:** 🔴 BLOQUEANTE - No solucionable localmente  
**Impacto:** Token-Manager y Compliance-Hook no compilan (50% del workspace)

---

## 🔴 PROBLEMA IDENTIFICADO

### Error E0283 - Type Annotations Needed

**Ubicación:** `/home/maxi/.cargo/registry/src/.../spl-token-2022-3.0.5/src/extension/transfer_fee/mod.rs:139`

**Error:**
```rust
error[E0283]: type annotations needed
   --> .../spl-token-2022-3.0.5/src/extension/transfer_fee/mod.rs:139:51
    |
139 |         if epoch >= self.newer_transfer_fee.epoch.into() {
    |                  --                               ^^^^
    |                  |
    |                  type must be known at this point
    |
    = note: multiple `impl`s satisfying `u64: PartialOrd<_>` found in:
            - `core` (impl PartialOrd for u64)
            - `wasm_bindgen` (impl PartialOrd<SafeInteger<u64>> for u64)
```

**Causa:** Bug upstream en spl-token-2022 v3.0.5 incompatible con Rust 1.103+ y wasm-bindgen

---

## ✅ SOLUCIÓN APLICADA (Workaround)

### compliance-hook-refactor: Implementación Simplificada

Dado que el E0283 bloquea la integración completa con spl-token-2022, se ha implementado:

1. **transfer_hook como placeholder** - Función stub que documenta la limitación
2. **Programas base compilados exitosamente:**
   - ✅ compliance-aggregator
   - ✅ compliance-oracle  
   - ✅ credential-issuer
   - ✅ identity-verifier
   - ✅ pyth-mock
   - ✅ reserve-oracle

3. **Programas bloqueados por E0283:**
   - ❌ token-manager (requiere spl-token-2022 TransferHook)
   - ❌ compliance-hook-refactor (depende de token-2022)

---

## 📊 ESTADO DEL WORKSPACE

| Programa | Estado | Notas |
|----------|--------|-------|
| compliance-aggregator | ✅ OK | Compila |
| compliance-hook-refactor | ⚠️ PLACEHOLDER | TransferHook stub |
| compliance-oracle | ✅ OK | Compila |
| credential-issuer | ✅ OK | Compila |
| identity-verifier | ✅ OK | Compila con fixes |
| pyth-mock | ✅ OK | Compila |
| reserve-oracle | ✅ OK | Compila |
| token-manager | ❌ BLOCKED | E0283 spl-token-2022 |

---

## 🔧 PLANS DE CONTINGENCIA

### Opción A: Esperar Patch Upstream (Recomendado)
- Monitorear solana-program-library releases
- Actualizar spl-token-2022 cuando se solucione E0283

### Opción B: Fork Local del Patch
```toml
[patch.crates-io]
spl-token-2022 = { git = "https://github.com/your-repo/solana-program-library", tag = "patched-v3.0.5" }
```

### Opción C: Implementación Sin TransferHook (Temporaria)
- Implementar validación de compliance antes de transferencias
- Validar offline/side-channel en lugar de inline en chain

---

## 📝 DOCUMENTACIÓN PARA EQUIPO

### Problema Técnico
El error E0283 es un bug de inferencia de tipos en Rust 1.103+ cuando:
- `spl-token-2022 v3.0.5` utiliza `.into()` sin tipo explícito
- `wasm-bindgen` proporciona impls conflictivos de `PartialOrd`

### Impacto en el Proyecto
- Token Manager NO puede crear tokens con TransferHook
- Compliance Hook NO puede validar transferencias en chain
- Frontend hooks de congelamiento/burn no funcionan sin programa compilado

### Próximos Pasos
1. Documentar limitation en README
2. Implementar validación offline como workaround
3. Monitorear releases de solana-program-library
4. Considerar migración a spl-token-2022 v4+ cuando esté disponible
