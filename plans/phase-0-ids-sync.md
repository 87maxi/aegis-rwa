# Plan de Implementación Fase 0.1: Sincronización de Program IDs

**Fecha:** 21 de Diciembre de 2026  
**Estado:** 🔴 CRÍTICO - Acción Inmediata Requerida  
**Dependencia:** Ninguna (bloqueante para todas las fases posteriores)

---

## 🔴 Problema Detectado

Los Program IDs entre `Anchor.toml` y `programs/solana-rwa/src/ids.rs` **NO SON CONSISTENTES**:

| Programa | Anchor.toml | ids.rs | Estado |
|----------|-------------|--------|--------|
| solana_rwa | `DNjvex2o6rmHTYy4E2PuvJYfJhcZW949zLi33YkX3zzH` | `6XDDBdZm8pqamteHWRHS2A8Ka4Pb6BkN5nCpWxWCzVpe` | ❌ Mismatch |
| identity_registry | `2xEt7FG9UMxsJfaZfUkvZt4o9SLWWgTwqM7Q72hjrHY8` | `6ULwDvPcDHFVET7oi172RSvE51oGmLC8PajxfnzVH5fc` | ❌ Mismatch |
| compliance_aggregator | `2EvfoTkUfvTvY4ckuDcXMbjzrYfG9kN35SycAm2HhBu3` | `9EbDbR12nkLx2t7iYDJCgvJrELM1cDKqLQHgVWG3vzY7` | ❌ Mismatch |

**Impacto:**
- ⚠️ CPIs entre programas NO funcionarán correctamente
- ⚠️ `cargo build` puede compilar pero fallará en ejecución
- ⚠️ Frontend no puede interactuar con programas correctamente
- 🔴 **Bloquea toda la Fase 0 y posteriores**

---

## 📋 Criterios de Aceptación

- [ ] Todos los Program IDs en `Anchor.toml` coinciden con `ids.rs`
- [ ] Todos los Program IDs coinciden con `web/src/config/solana.ts`
- [ ] Todos los Program IDs coinciden con `solana-rwa/txtx.yml`
- [ ] `cargo build --workspace` sin errores
- [ ] Tests unitarios pasan

---

## 🎯 Solución Propuesta

### Opción A: Usar IDs de Anchor.toml (Recomendada)

Esta es la opción estándar de Anchor. Los IDs de `Anchor.toml` son los "official" y deben propagarse a todos los archivos.

**Pasos:**
1. Extraer IDs de `Anchor.toml`
2. Actualizar `ids.rs` con esos valores
3. Actualizar `web/src/config/solana.ts`
4. Actualizar `solana-rwa/txtx.yml`

### Opción B: Regenerar Todos los IDs

Si se cree que los IDs en ambos archivos están desactualizados:
1. `anchor keys list` para obtener IDs actuales
2. Actualizar todos los archivos simultáneamente

---

## 📝 Procedimiento Detallado

### Paso 1: Extraer IDs de Anchor.toml

```bash
cd /home/maxi/Documentos/source/codecrypto/rust/rwa/solana-rwa

# Extraer IDs actualizados
ANCHOR_COMPLIANCE=$(grep "compliance_aggregator" Anchor.toml | awk -F'"' '{print $2}')
ANCHOR_RWA=$(grep "solana_rwa" Anchor.toml | awk -F'"' '{print $2}')
ANCHOR_IDENTITY=$(grep "identity_registry" Anchor.toml | awk -F'"' '{print $2}')

echo "Compliance: $ANCHOR_COMPLIANCE"
echo "RWA: $ANCHOR_RWA"
echo "Identity: $ANCHOR_IDENTITY"
```

### Paso 2: Actualizar ids.rs

**Archivo:** `programs/solana-rwa/src/ids.rs`

```rust
// Replace las siguientes líneas (alrededor de líneas 49-57):

pub const SOLANA_RWA_PROGRAM_ID: &str = "DNjvex2o6rmHTYy4E2PuvJYfJhcZW949zLi33YkX3zzH";
pub const IDENTITY_REGISTRY_PROGRAM_ID: &str = "2xEt7FG9UMxsJfaZfUkvZt4o9SLWWgTwqM7Q72hjrHY8";
pub const COMPLIANCE_AGGREGATOR_PROGRAM_ID: &str = "2EvfoTkUfvTvY4ckuDcXMbjzrYfG9kN35SycAm2HhBu3";
```

### Paso 3: Actualizar web/src/config/solana.ts

**Archivo:** `web/src/config/solana.ts`

```typescript
// Find the PROGRAM_IDS.localnet section and update:

export const PROGRAM_IDS = {
  localnet: {
    solanaRwa: "DNjvex2o6rmHTYy4E2PuvJYfJhcZW949zLi33YkX3zzH",
    identityRegistry: "2xEt7FG9UMxsJfaZfUkvZt4o9SLWWgTwqM7Q72hjrHY8",
    complianceAggregator: "2EvfoTkUfvTvY4ckuDcXMbjzrYfG9kN35SycAm2HhBu3",
  },
  // ... other environments
};
```

### Paso 4: Actualizar txtx.yml

**Archivo:** `solana-rwa/txtx.yml`

```yaml
# Find the localnet section under environments:

localnet:
  # ... other config
  solana_rwa_program_id: "DNjvex2o6rmHTYy4E2PuvJYfJhcZW949zLi33YkX3zzH"
  identity_registry_program_id: "2xEt7FG9UMxsJfaZfUkvZt4o9SLWWgTwqM7Q72hjrHY8"
  compliance_aggregator_program_id: "2EvfoTkUfvTvY4ckuDcXMbjzrYfG9kN35SycAm2HhBu3"
```

### Paso 5: Validar Sincronización

```bash
# Compilar para verificar
cargo build --workspace

# Ejecutar tests
cargo test

# Verificar TypeScript
cd web && npm run lint
```

---

## 🧪 Validación

### Script de Validación Rápida

```bash
#!/bin/bash
# scripts/verify-ids-sync.sh

cd solana-rwa

# Extraer IDs
ANCHOR_COMPLIANCE=$(grep "compliance_aggregator" Anchor.toml | awk -F'"' '{print $2}')
ANCHOR_RWA=$(grep "solana_rwa" Anchor.toml | awk -F'"' '{print $2}')
ANCHOR_IDENTITY=$(grep "identity_registry" Anchor.toml | awk -F'"' '{print $2}')

IDS_COMPLIANCE=$(grep "COMPLIANCE_AGGREGATOR_PROGRAM_ID" programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')
IDS_RWA=$(grep "SOLANA_RWA_PROGRAM_ID" programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')
IDS_IDENTITY=$(grep "IDENTITY_REGISTRY_PROGRAM_ID" programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')

echo "=== Verificación de Program IDs ==="

if [[ "$ANCHOR_COMPLIANCE" == "$IDS_COMPLIANCE" ]]; then
    echo "✅ Compliance Aggregator IDs coinciden"
else
    echo "❌ Compliance Aggregator IDs NO coinciden"
    echo "   Anchor: $ANCHOR_COMPLIANCE"
    echo "   IDs:    $IDS_COMPLIANCE"
fi

if [[ "$ANCHOR_RWA" == "$IDS_RWA" ]]; then
    echo "✅ Solana RWA IDs coinciden"
else
    echo "❌ Solana RWA IDs NO coinciden"
    echo "   Anchor: $ANCHOR_RWA"
    echo "   IDs:    $IDS_RWA"
fi

if [[ "$ANCHOR_IDENTITY" == "$IDS_IDENTITY" ]]; then
    echo "✅ Identity Registry IDs coinciden"
else
    echo "❌ Identity Registry IDs NO coinciden"
    echo "   Anchor: $ANCHOR_IDENTITY"
    echo "   IDs:    $IDS_IDENTITY"
fi
```

---

## 📊 Checklist de Ejecución

- [ ] **Paso 1:** Extraer IDs de `Anchor.toml`
- [ ] **Paso 2:** Actualizar `programs/solana-rwa/src/ids.rs`
- [ ] **Paso 3:** Actualizar `web/src/config/solana.ts`
- [ ] **Paso 4:** Actualizar `solana-rwa/txtx.yml`
- [ ] **Paso 5:** Ejecutar `cargo build --workspace`
- [ ] **Paso 6:** Ejecutar `cargo test`
- [ ] **Paso 7:** Ejecutar `npm run lint` en `web/`
- [ ] **Paso 8:** Verificar con `scripts/verify-ids-sync.sh`
- [ ] **Paso 9:** Commit de cambios
- [ ] **Paso 10:** Documentar en CHANGELOG.md

---

## ⚠️ Precauciones

1. **Backup primero:**
   ```bash
   git add .
   git commit -m "backup: before ID sync"
   ```

2. **No mezclar entornos:** Asegurar que solo se actualizan los IDs de `localnet`, no los de `devnet` o `mainnet`

3. **Verificar entorno web:** Si el frontend ya está en ejecución, detenerlo y reiniciar:
   ```bash
   cd web && npm run dev
   ```

---

## 🔗 Referencias

- [Anchor.toml Documentation](https://book.anchor-lang.com/anchor_toml.html)
- [Anchor CLI Keys](https://projects.analytics.anchor-lang.com/cli/keys)
- [Program IDs in Anchor](https://www.anchor-lang.com/docs/running#anchor-keys-list)

---

**Documento generado:** 21 de Diciembre de 2026  
**Estado:** 🔴 Bloqueante - Acción Requerida  
**Prioridad:** Crítica
