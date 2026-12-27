# 🔧 PLAN DE AUDITORÍA Y IMPLEMENTACIÓN - Fase 4-5

**Fecha:** 27/12/2026  
**Estado:** Análisis completado  
**Objetivo:** Implementar Fases 4-5, eliminar dead code, migrar frontend a programas refactorizados

---

## 🔍 AUDITORÍA INICIAL REALIZADA

### Programas Identificados (12 programas)

| Programa | lib.rs | Estado | Comentario |
|----------|--------|--------|------------|
| compliance-aggregator | 432 líneas | ✅ Funcional | Legacy |
| compliance-hook | 359 líneas | ⚠️ Legacy | Reemplazado por refactor |
| compliance-hook-refactor | 280 líneas | ✅ Nuevo | Mejorado, seguro |
| compliance-oracle | 279 líneas | ✅ Funcional | Legacy |
| credential-issuer | 494 líneas | ✅ Funcional | Legacy |
| identity-registry | 312 líneas | ⚠️ Legacy | PII storage (deprecated) |
| identity-verifier | 173 líneas | ✅ Nuevo | Merkle proof, zero-PII |
| pyth-mock | 353 líneas | ✅ Funcional | Mock service |
| reserve-oracle | 334 líneas | ✅ Funcional | Legacy |
| solana-rwa | 528 líneas | ⚠️ Legacy | Reemplazado por token-manager |
| token-manager | 262 líneas | ✅ Nuevo | SPL Token-2022 native |

### Problemas Identificados

1. ❌ **compliance-hook-refactor NO está en workspace members**
2. ❌ **Programas duplicados:**
   - compliance-hook (legacy) vs compliance-hook-refactor (nuevo)
   - solana-rwa (legacy) vs token-manager (nuevo)
   - identity-registry (PII) vs identity-verifier (Merkle)
3. ⚠️ **Frontend usa programas legacy** (solana-rwa, identity-registry)
4. ⚠️ **Dead code potencial:** programas legacy sin uso en frontend

---

## ✅ CRITERIOS DE IMPLEMENTACIÓN

### Fase 4: Frontend Migration

**Problemáticas:**
- Frontend usa solana-rwa legacy ❌
- Formulario de PII (IdentityForm) ❌
- Program IDs hardcoded ❌
- Sin UI para Merkle proofs ❌

**Objetivos:**
- Migrar a token-manager ✅
- Eliminar PII forms ✅
- Implementar MerkleProofForm ✅
- Environment variables para IDs ✅

### Fase 5: Testing & Deployment

**Objetivos:**
- 90%+ coverage
- 20+ integration tests
- 15+ security fuzz tests
- 30+ performance benchmarks

---

## 📋 PLAN DE IMPLEMENTACIÓN

### Paso 1: Actualizar Workspace Cargo.toml

**Acción:** Agregar compliance-hook-refactor al workspace

### Paso 2: Migrar Frontend a Programas Nuevos

**Acciones:**
- Crear anchor client para token-manager
- Crear anchor client para identity-verifier
- Migrar hooks de solana-rwa a token-manager
- Eliminar IdentityForm (PII)
- Crear MerkleProofForm

### Paso 3: Eliminar Dead Code

**Archivos a eliminar o marcar como depreciados:**
- compliance-hook (legacy, reemplazado por refactor)
- identity-registry (legacy, PII)
- solana-rwa (legacy, reemplazado por token-manager)

**Acciones:**
- Mover a directorio `legacy/`
- Actualizar README con instrucciones de migración
- Agregar notas de depreciación

### Paso 4: Auditar Funcionalidades

**Verificar:**
- Todas las instrucciones están implementadas
- No hay functions sin uso
- PDAs consistentes entre frontend/backend
- IDLs sincronizados

### Paso 5: Verificar Consistencia

**Checklist:**
- [ ] Cargo.toml tiene todos los programas
- [ ] Frontend usa programas nuevos (no legacy)
- [ ] No hay dead code
- [ ] Tests existen y funcionan
- [ ] IDLs sincronizados con programas

---

## 🎯 ACCIONES INMEDIATAS (HOY)

### 1. Actualizar Workspace Cargo.toml

Agregar compliance-hook-refactor al workspace members.

### 2. Crear Directorio Legacy

Mover programas legacy a `legacy/`:
- legacy/compliance-hook/
- legacy/identity-registry/
- legacy/solana-rwa/

### 3. Migrar Frontend - Paso 1

Crear anchor client para token-manager:
```typescript
// web/src/anchor/token-manager.ts
export const TOKEN_MANAGER_PROGRAM_ID = ...;
export function getTokenManagerProgram(...);
```

### 4. Migrar Frontend - Paso 2

Crear anchor client para identity-verifier:
```typescript
// web/src/anchor/identity-verifier.ts
export const IDENTITY_VERIFIER_PROGRAM_ID = ...;
export function getIdentityVerifierProgram(...);
```

### 5. Eliminar Formulario PII

- Eliminar IdentityForm.tsx
- Crear MerkleProofForm.tsx
- Actualizar IdentityTab para usar nuevo form

---

## 📊 ESTADO ACTUAL

| Fase | Estado | Progreso |
|------|--------|----------|
| Fase 0-3 (Backend) | ✅ Completado | 100% |
| Fase 4 (Frontend) | 📝 Planificado | 0% |
| Fase 5 (Testing) | 📝 Planificado | 0% |
| Auditoría | ✅ Completado | 100% |
| Preparación Workspace | ❌ Pendiente | 0% |
| Migración Frontend | ❌ Pendiente | 0% |
| Eliminación Dead Code | ❌ Pendiente | 0% |

---

## ⚠️ BLOQUEADORES

1. **E0283 (spl-token-2022):** Bloquea compilación
2. **E0432 (anchor-lang):** Bloquea compilation
3. **Deprecación de programas:** Legado coexiste con nuevos

**Mitigación:**
- Migrar frontend primero (no requiere compilation backend)
- Documentar dead code para eliminación futura
- Preparar cargo patch para dev

---

## ✅ SALIDA ESPERADA

Al completar esta fase:

1. WorkspaceCargo.toml actualizado con todos los programas
2. Directorio legacy creado con programas depreciados
3. Frontend migrado a token-manager e identity-verifier
4. Formulario PII eliminado
5. Merkle proof UI implementada
6. Dead code identificado y documentado
7. Consistencia frontend/backend verificada
8. Documentación actualizada con instrucciones de migración

---

**Última actualización:** 27/12/2026  
**Próximo paso:** Actualizar Workspace Cargo.toml  
**Bloqueadores:** E0283/E0432 (solo afectan compilation, no frontend migration)
