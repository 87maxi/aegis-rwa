# 🗑️ ELIMINACIÓN DE DEAD CODE - DOCUMENTACIÓN

**Fecha:** 27/12/2026  
**Estado:** En Proceso  
**Prioridad:** ALTA

---

## 📋 PROGRAMAS LEGACY IDENTIFICADOS

### Programas Movidos a `/legacy/`:

1. **`solana-rwa/`** → `legacy/solana-rwa/`
   - **Estado:** Deprecated
   - **Reemplazado por:** `token-manager`
   - **Motivo:** Implementación nativa SPL Token-2022
   
2. **`identity-registry/`** → `legacy/identity-registry/`
   - **Estado:** Deprecated  
   - **Reemplazado por:** `identity-verifier`
   - **Motivo:** Zero-PII Merkle proofs
   
3. **`compliance-hook/`** → `legacy/compliance-hook/`
   - **Estado:** Deprecated
   - **Reemplazado por:** `compliance-hook-refactor`
   - **Motivo:** Account constraints y owner validation

---

## 📋 CLIENTS ANCHOR LEGACY IDENTIFICADOS

### Clientes que NO deben ser eliminados AÚN:

Los siguientes clients anchors legacy siguen siendo usados por hooks:

| Archivo Legacy | Hooks que lo usan | Estado | Acción |
|----------------|-------------------|--------|--------|
| `web/src/anchor/solana-rwa.ts` | useAgentOperations, useFreezeOperations, useTokenQuery | ⚠️ MIGRANDO | Esperar migración hooks |
| `web/src/anchor/identity.ts` | useIdentityActions | ⏳ PENDIENTE | Migrar a identity-verifier |
| `web/src/anchor/compliance.ts` | useComplianceActions | ⏳ PENDIENTE | Migrar a compliance-hook-refactor |

### Clientes Nuevos (Listos para usar):

| Archivo Nuevo | Hooks Alternativos | Estado |
|---------------|-------------------|--------|
| `web/src/anchor/token-manager.ts` | Use directamente desde componentes | ✅ Listo |
| `web/src/anchor/identity-verifier.ts` | MerkleProofForm | ✅ Listo |

---

## 📋 HOOKS LEGACY IDENTIFICADOS

### Hooks que deben ser migrados:

1. **`useAgentOperations.ts`**
   - **Usa:** `@/anchor/solana-rwa`
   - **Debe migrar a:** `token-manager` + `PROGRAM_IDS[network]?.solanaRwa`
   - **Prioridad:** MEDIA (ya migrado program IDs, falta migrar client)
   
2. **`useFreezeOperations.ts`**
   - **Usa:** `@/anchor/solana-rwa`
   - **Debe migrar a:** `token-manager` + `PROGRAM_IDS[network]?.solanaRwa`
   - **Prioridad:** MEDIA (ya migrado program IDs, falta migrar client)
   
3. **`useTokenQuery.ts`**
   - **Usa:** `@/anchor/solana-rwa`
   - **Debe migrar a:** `token-manager` + `PROGRAM_IDS[network]?.solanaRwa`
   - **Prioridad:** MEDIA (ya migrado program IDs, falta migrar client)
   
4. **`useIdentityActions.ts`**
   - **Usa:** `@/anchor/identity`
   - **Debe migrar a:** `identity-verifier`
   - **Prioridad:** ALTA
   
5. **`useComplianceActions.ts`**
   - **Usa:** `@/anchor/compliance`
   - **Debe migrar a:** `compliance-hook-refactor`
   - **Prioridad:** ALTA

---

## 📋 COMPONENTS LEGACY IDENTIFICADOS

### Components que deben ser eliminados:

1. **`IdentityForm.tsx`**
   - **Usa:** `addIdentity`, `removeIdentity` (legacy)
   - **Debe reemplazar por:** `MerkleProofForm.tsx`
   - **Prioridad:** ALTA
   - **Bloqueo:** Depende de migración de `useIdentityActions.ts`

---

## 🔄 ESTRATEGIA DE MIGRACIÓN

### Fase 1: Migración de Program IDs ✅ (COMPLETADA)
- [x] Eliminar hardcoded program IDs de useAgentOperations
- [x] Eliminar hardcoded program IDs de useFreezeOperations
- [x] Eliminar hardcoded program IDs de useTokenQuery
- [x] Todos usan `PROGRAM_IDS[network]?.solanaRwa`

### Fase 2: Migración de Clients Anchor 🔄 (EN PROGRESO)
- [ ] Migrate `useAgentOperations.ts` a `token-manager`
- [ ] Migrate `useFreezeOperations.ts` a `token-manager`
- [ ] Migrate `useTokenQuery.ts` a `token-manager`
- [ ] Migrate `useIdentityActions.ts` a `identity-verifier`
- [ ] Migrate `useComplianceActions.ts` a `compliance-hook-refactor`

### Fase 3: Eliminación de Dead Code ⏳ (PENDIENTE)
- [ ] Eliminar `web/src/anchor/solana-rwa.ts` (tras migrar hooks)
- [ ] Eliminar `web/src/anchor/identity.ts` (tras migrar hooks)
- [ ] Eliminar `web/src/anchor/compliance.ts` (tras migrar hooks)
- [ ] Eliminar `IdentityForm.tsx` (tras migrar a MerkleProofForm)

---

## ⚠️ NOTAS IMPORTANTES

1. **NO ELIMINAR clients anchors legacy YA**:
   - Aún son usados por hooks existentes
   - Primero completar migración de hooks
   - Luego eliminar clients anchors legacy

2. **Migración incremental**:
   - Cada hook debe migrarse individualmente
   - Verificar que funcione antes de eliminar legacy
   - Testing exhaustivo después de cada migración

3. **Dependencias cruzadas**:
   - IdentityForm depende de useIdentityActions
   - useIdentityActions depende de @/anchor/identity
   - Identificar y resolver dependencias antes de eliminar

---

**Próxima acción:** Migrate useIdentityActions.ts a identity-verifier
