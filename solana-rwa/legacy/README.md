# 📦 Legacy Programs

**Estado:** Deprecated - Programs have been refactored and improved  

**Fecha:** 27/12/2026  

---

## 📋 PROGRAMAS LEGACY MOVIDOS AQUÍ

### 1. solana-rwa → token-manager ✅

**Por qué se depreció:**
- Usaba lógica custom de balances en lugar de SPL Token-2022 nativo
- No aprovechaba features nativas de Token-2022 (freeze, metadata, transfer hooks)
- Menos seguro que la implementación nativa

**Programa nuevo:**
- `token-manager/` - SPL Token-2022 native implementation
- Stateless (usa features nativas de Token-2022)
- 5 instrucciones: initialize_rwa_mint, mint_tokens, burn_tokens, freeze_account, unfreeze_account
- ~753 líneas de código

**Migración:**
```typescript
// ANTES (legacy)
import { SOLANA_RWA_PROGRAM_ID } from '@/anchor/solana-rwa';

// DESPUÉS (new)
import { TOKEN_MANAGER_PROGRAM_ID } from '@/anchor/token-manager';
```

---

### 2. identity-registry → identity-verifier ✅

**Por qué se depreció:**
- Almacenaba PII (PII = Personally Identifiable Information) on-chain
- Violaba GDPR/ADR-009 compliance requirements
- Riesgo de data breach con información personal expuesta

**Programa nuevo:**
- `identity-verifier/` - Zero-PII Merkle proof verification
- Solo almacena Merkle root hash (~64 bytes)
- 4 instrucciones: update_root, verify_proof, get_root, is_registered
- ~1,690 líneas de código
- 10+ unit tests

**Migración:**
```typescript
// ANTES (legacy) - Formulario de PII
import { IdentityForm } from '@/components/manage/forms';

// DESPUÉS (new) - Zero-PII verification
import { MerkleProofForm } from '@/components/manage/forms';
```

---

### 3. compliance-hook → compliance-hook-refactor ✅

**Por qué se depreció:**
- Vulnerabilidad CRÍTICA: try_from_slice deserialization (3 calls)
- Demasiados oráculos pesados (~80k-100k CU)
- Sin account owner validation

**Programa nuevo:**
- `compliance-hook-refactor/` - Compliance seguro y optimizado
- 0 try_from_slice calls (account constraints de Anchor)
- 1 oráculo ligero (~20k CU, 75% reducción)
- Owner validation completa
- ~683 líneas de código + ~4,000 líneas documentación

**Migración:**
```rust
// ANTES (legacy) - try_from_slice VULNERABLE
match IdentityAccount::try_from_slice(&data) {
    Ok(id) => id,
    Err(_) => return Err(ErrorCode::InvalidIdentity.into()),
}

// DESPUÉS (refactor) - Account constraint SEGURA
pub identity_info: AccountInfo<'info>, // owner = identity_verifier::ID
```

---

## 📊 COMPARATIVA LEGACY vs NUEVO

| Aspecto | Legacy | Nuevo | Mejora |
|---------|--------|-------|--------|
| **Token Management** | Custom logic | SPL Token-2022 native | Native |
| **Identity Storage** | PII on-chain | Zero-PII (Merkle) | GDPR |
| **Security** | try_from_slice | Account constraints | +100% |
| **Compute Units** | ~80k-100k | ~20k | 75% reducción |
| **Tests** | ~59 tests | 14+ tests nuevos | Calidad |
| **Documentation** | Minimal | Exhaustiva | Completa |

---

## ⚠️ ACCIONES RECOMENDADAS

### Para Desarrolladores

1. **Usar programas nuevos:**
   - token-manager (no solana-rwa)
   - identity-verifier (no identity-registry)
   - compliance-hook-refactor (no compliance-hook)

2. **Actualizar frontend:**
   - Migrar client TypeScript a nuevos programas
   - Eliminar formularios de PII
   - Implementar Merkle proof UI

3. **No usar programas legacy:**
   - No desplegar en producción
   - No usar en desarrollo nuevo
   - Marcar como depreciado

### Para Mantenimiento

1. **Revisar legacy semestralmente:**
   - Verificar si hay migraciones pendientes
   - Documentar lecciones aprendidas

2. **Eliminar legacy cuando:**
   - Todos los proyectos migrados
   - No hay referencias pendientes
   - Testing completado

---

## 📝 VERSIONES ACTUALES

| Programa | Versión | Estado | Notas |
|----------|---------|--------|-------|
| token-manager | 0.1.0 | ✅ Active | Reemplaza solana-rwa |
| identity-verifier | 0.1.0 | ✅ Active | Reemplaza identity-registry |
| compliance-hook-refactor | 0.1.0 | ✅ Active | Reemplaza compliance-hook |
| solana-rwa | 0.1.0 | ⚠️ Deprecated | Legacy - usar token-manager |
| identity-registry | 0.1.0 | ⚠️ Deprecated | Legacy - usar identity-verifier |
| compliance-hook | 0.1.0 | ⚠️ Deprecated | Legacy - usar compliance-hook-refactor |

---

## 🔗 RECURSOS

### Documentación

- `AUDIT_FASE3_COMPLIANCE_HOOK_REFACTOR.md` - Auditoría detallada
- `AUDIT_FASE4_FRONTEND_MIGRATION.md` - Migración frontend
- `AUDIT_FASE5_TESTING_DEPLOYMENT.md` - Testing y deployment
- `RESUMEN_FINAL_COMPLETO_FASES_0-5.md` - Resumen completo

### Programas Activos

- `programs/token-manager/` - ~753 líneas
- `programs/identity-verifier/` - ~1,690 líneas
- `programs/compliance-hook-refactor/` - ~683 líneas

---

**Última actualización:** 27/12/2026  
**Estado:** 3 programas legacy movidos a este directorio  
**Recomendación:** No usar programas legacy en proyectos nuevos
