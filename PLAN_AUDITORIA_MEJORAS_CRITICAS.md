# 📋 Plan de Implementación - Auditoría y Mejoras Críticas

**Fecha:** 29 de Diciembre de 2026  
**Estado Actual:** Auditoría completada - 67 marcadores TODO/placeholder identificados  
**Objetivo:** Eliminar código legacy, fix hardcodeado, implementar hooks restantes

---

## 🔴 Problemas Críticos Identificados

### Problema 1: Código Hardcodeado en Frontend
**Impacto:** Alto - ROMPE multi-network compatibility

**Ubicaciones:**
1. `web/src/wallet/WalletProvider.tsx:94`: `|| 'http://localhost:8899'`
2. `web/src/anchor/identity-verifier.ts`: Hardcoded RPC URLs
3. `web/src/hooks/useComplianceActions.ts`: Hardcoded `https://api.devnet.solana.com`
4. `web/src/hooks/useTokenQuery.ts`: Hardcoded RPC endpoints

**Código Problemático:**
```typescript
// BEFORE - Hardcoded
const provider = new AnchorProvider(
  new Connection('https://api.devnet.solana.com'), // ❌ HARDCODED
  (window as any).solana as any,
  AnchorProvider.defaultOptions()
);
```

**Solución Esperada:**
```typescript
// AFTER - Configuración desde config
const { getConnectionUrl } = await import('@/config/solana');
const rpcUrl = getConnectionUrl(network);
const provider = new AnchorProvider(
  new Connection(rpcUrl),
  wallet,
  AnchorProvider.defaultOptions()
);
```

---

### Problema 2: 22 Marcadores TODO sin Implementación
**Impacto:** Crítico - Funcionalidades bloqueadas

**Archivos con TODOs:**
| Archivo | TODOs | Estado |
|---------|-------|--------|
| `useIdentityActions.ts` | 2 (registerIdentity, getIdentity) | ⚠️ |
| `useComplianceActions.ts` | 5 (todas funciones) | ❌ |
| `useTokenQuery.ts` | 5 (todas consultas) | ❌ |
| `useTokenList.ts` | 0 (tiene logs excesivos) | ⚠️ |

**Código Placeholder:**
```typescript
// useComplianceActions.ts - TODOS están así
const addComplianceModule = async (aggregatorAccount, tokenProgramId, moduleProgramId) => {
  // TODO: Implement with anchor-program
  setSignature('pending');
  return { success: false, error: 'Implementation pending' };
}
```

---

### Problema 3: Logs de Debug en Producción
**Impacto:** Medio - Contamina console de producción

**`useTokenList.ts`:** 20+ console.logs incluyendo:
- `[useTokenList] fetchTokenList called`
- `[useTokenList] Processing account ...`
- `[useTokenList] Owner from offset 8: ...`
- `[useTokenList] Raw bytes (offset 8-40): ...`

**Debería ser:**
```typescript
// Solo errores críticos, DEBUG mode opcional
if (process.env.NODE_ENV === 'development') {
  console.debug('[useTokenList] Fetching...');
}
```

---

### Problema 4: Complejidad Algorítmica Ineficiente
**Impacto:** Alto - Performance en producción

**`useTokenList.ts`:** 
```typescript
// ❌ INEFICIENTE
const allAccountsRaw = await connection.getProgramAccounts(programId);
// Luego filtra en memoria por owner
for (const { pubkey, account } of allAccounts) {
  if (accountOwner !== ownerBase58) continue;
}
```

**Problema:** Scanea TODAS las cuentas del programa aunque la mayoría no sean del owner.

**Solución:** Usar filtro de RPC o derivar PDA específica del owner.

---

### Problema 5: Integración Wallet Inconsistente
**Impacto:** Alto - UX inconsistente

**Patrones encontrados:**
```typescript
// Patrón 1: window.solana directo
(window as any).solana?.publicKey

// Patrón 2: useWallet hook
const { publicKey } = useWallet();

// Patrón 3: useWalletManager custom hook
const { publicKey } = useWalletManager();
```

**Debería ser:** Patrón único usando `@solana/wallet-adapter-react` hooks.

---

### Problema 6: Código Legacy Sin Implementación
**Impacto:** Alto - Funcionalidades rotas

**Hooks sin implementar:**
1. `useTokenCreate.ts` - Creación de tokens
2. `useTokenActions.ts` - Acciones generales
3. `useIdentityActions.ts` - registerIdentity, getIdentity
4. `useComplianceActions.ts` - Compliance aggregator completo

---

## 🎯 Plan de Implementación por Fases

### Fase 0: Remover Código Legacy y Placeholder (CRÍTICO)
**Objetivo:** Eliminar TODOs, funciones placeholder, logs de debug

#### Tareas:
1. **Eliminar `useComplianceActions.ts`** - No implementado, reemplazar con `compliance-hook-refactor`
2. **Eliminar `useTokenQuery.ts`** - Reemplazar con queries directas de Anchor
3. **Limpiar `useTokenList.ts`** - Remover 20+ console.logs
4. **Remover `useWalletLogger()` y `useEthereumShield()` hooks** - No usados, causar confusion
5. **Eliminar `window.solana` usage** - Migrar a `useWallet` hook

#### Criterios de Aceptación:
- [ ] 0 marcadores TODO en hooks
- [ ] 0 console.logs en production code
- [ ] 100% de hooks usan `useWallet` de wallet-adapter
- [ ] Tests pasan sin warnings de placeholder

#### Archivos a Modificar:
- `web/src/hooks/useComplianceActions.ts` → ELIMINAR
- `web/src/hooks/useTokenQuery.ts` → REESCRIBIR o ELIMINAR
- `web/src/hooks/useTokenList.ts` → Limpiar logs
- `web/src/wallet/WalletProvider.tsx` → Usar useWallet
- `web/src/hooks/useWalletLogger.ts` → ELIMINAR
- `web/src/hooks/useEthereumShield.ts` → ELIMINAR

---

### Fase 1: Fix Harcoded URLs (CRÍTICO)
**Objetivo:** Centralizar configuración de RPC endpoints

#### Tareas:
1. **Actualizar `web/src/config/solana.ts`** - Agregar todas las URLs de red
2. **Actualizar todos los Anchors Providers** - Usar `getConnectionUrl(network)`
3. **Actualizar `.env.example`** - Variables claras para cada red

#### Criterios de Aceptación:
- [ ] 0 hardcoded RPC URLs en código
- [ ] Todas las URLs configuradas en config.ts
- [ ] `.env.example` tiene todas las variables necesarias
- [ ] Type-check pasa sin errors

#### Archivos a Modificar:
- `web/src/config/solana.ts`
- `web/src/anchor/identity-verifier.ts`
- `web/src/hooks/useComplianceActions.ts`
- `web/src/components/*.tsx`

---

### Fase 2: Implementar Hooks Faltantes (ALTO)
**Objetivo:** Implementar funcionalidades bloqueadas

#### Tareas:
1. **`useIdentityActions.ts`:**
   - Implementar `registerIdentity` con Merkle proof
   - Implementar `getIdentity` con account query

2. **`useTokenList.ts`:**
   - Optimizar con PDA derivation en lugar de scan completo
   - Mejorar parsing de accounts

3. **`useTokenCreate.ts`:**
   - Implementar creación de token con token-manager
   - Validar inputs (name, symbol, decimals, authority)

4. **`useTokenActions.ts`:**
   - Agregar actions faltantes

#### Criterios de Aceptación:
- [ ] Todos los hooks implementados con 100% type safety
- [ ] Tests unitarios creados para cada hook
- [ ] Code coverage > 80%
- [ ] Documentation comments agregados

#### Archivos a Modificar:
- `web/src/hooks/useIdentityActions.ts`
- `web/src/hooks/useTokenList.ts`
- `web/src/hooks/useTokenCreate.ts`
- `web/src/hooks/useTokenActions.ts`

---

### Fase 3: Tests Mollusk (MEDIO)
**Objetivo:** Tests automatizados para programas Rust

#### Tareas:
1. **`tests/token-manager/`:**
   - `test_token_manager.bankrun.ts` - Mint, Burn, Freeze
   - `test_token_security.bankrun.ts` - Authority checks

2. **`tests/identity-verifier/`:**
   - `test_identity.bankrun.ts` - UpdateRoot, VerifyProof
   - `test_identity_security.bankrun.ts` - Bump seeds

3. **`tests/compliance-hook-refactor/`:**
   - `test_compliance.bankrun.ts` - Initialize, UpdateConfig, Pause
   - `test_compliance_security.bankrun.ts` - Authority validation

#### Criterios de Aceptación:
- [ ] Tests Mollusk ejecutables con `anchor run test-mollusk`
- [ ] Coverage > 70% para programas críticos
- [ ] Tests pasan en localnet
- [ ] CI/CD integrado

---

### Fase 4: Integration Tests (BAJO)
**Objetivo:** Tests end-to-end para flujos completos

#### Tareas:
1. **Tests de Flujo Completo:**
   - `tests/integration/flow-create-token.ts` - Crear token + mint + transfer
   - `tests/integration/flow-verify-identity.ts` - Register + verify
   - `tests/integration/flow-compliance.ts` - Compliance checks

2. **UI Component Tests:**
   - Component testing para forms de tokens
   - Wallet connect flow tests

#### Criterios de Aceptación:
- [ ] Tests integration pasan
- [ ] UI component tests cubren flujos principales
- [ ] No flaky tests

---

### Fase 5: Documentation y Commits (MEDIO)
**Objetivo:** Documentación completa y commits descriptivos

#### Tareas:
1. **Documentación:**
   - Actualizar `README.md`
   - `HOOKS_IMPLEMENTATION.md` - Todos los hooks
   - `CONFIGURATION_GUIDE.md` - Variables de entorno

2. **Commits Descriptivos:**
   - Commit por fase con detalles completos
   - Body explica problemas resueltos

---

## 📊 Matriz de Prioridades

| Fase | Impacto | Complejidad | Dependencias | Prioridad |
|------|---------|-------------|--------------|-----------|
| 0: Remove Legacy | 🔴 Crítico | 🟢 Baja | None | **1** |
| 1: Fix Hardcoded | 🔴 Crítico | 🟢 Baja | Fase 0 | **2** |
| 2: Implement Hooks | 🟠 Alto | 🟡 Media | Fase 1 | **3** |
| 3: Mollusk Tests | 🟡 Medio | 🟡 Media | None | **4** |
| 4: Integration Tests | 🟡 Medio | 🟠 Alta | Fase 3 | **5** |
| 5: Documentation | 🟢 Bajo | 🟢 Baja | All | **6** |

---

## 🚀 Orden de Implementación Jerárquica

```
Fase 0 (Remove Legacy)
    ↓ (sin dependencias)
Fase 1 (Fix Hardcoded URLs)
    ↓ (usar config.ts)
Fase 2 (Implement Hooks)
    ↓ (hooks necesitan config.ts)
Fase 3 (Mollusk Tests)
    ↓ (hooks implementados)
Fase 4 (Integration Tests)
    ↓ (tests unitarios pasando)
Fase 5 (Documentation)
    ↓ (todo implementado)
```

---

## ⚠️ Riesgos y Mitigaciones

| Riesgo | Impacto | Probabilidad | Mitigación |
|--------|---------|--------------|------------|
| Breaking changes en IDLs | Alto | Medio | Versionar IDLs, mantener legacy |
| Tests Mollusk fallan | Alto | Alto | Usar Bankrun como fallback |
| Performance issues | Medio | Medio | Benchmark antes de deploy |
| Wallet integration | Alto | Bajo | Usar wallet-adapter oficial |

---

## 📝 Reglas de Implementación

1. **Type Safety First:** Todos los hooks con tipos TypeScript completos
2. **No More Hardcoded:** URLS en config, nada hardcodeado
3. **Zero Logs in Production:** Solo errors en production mode
4. **Test Coverage:** Mínimo 70% para todos los hooks
5. **Documentation:** JSDoc comments para todas las funciones públicas
6. **Atomic Commits:** Cada commit = una funcionalidad completa

---

## 🎯 Métricas de Éxito

| Métrica | Actual | Objetivo |
|---------|--------|----------|
| Marcadores TODO | 67 | 0 |
| Hardcoded URLs | 5 | 0 |
| Console.logs prod | 20+ | 0 |
| Hooks implementados | 3/18 | 18/18 |
| Code coverage | N/A | >70% |
| Tests pasando | 0 | 100% |
| Type-check errors | 0 | 0 |

---

## 📦 Deliverables por Fase

### Fase 0 Deliverables:
- [ ] `useComplianceActions.ts` → ELIMINADO
- [ ] `useTokenQuery.ts` → REESCRITO
- [ ] `useTokenList.ts` → Limpiar logs
- [ ] `WalletProvider.tsx` → Patrones consistentes

### Fase 1 Deliverables:
- [ ] `config/solana.ts` → Todas URLs
- [ ] `.env.example` → Variables claras
- [ ] Todos Anchors → Usar getConnectionUrl()

### Fase 2 Deliverables:
- [ ] `useIdentityActions.ts` → Implementado
- [ ] `useTokenList.ts` → Optimizado
- [ ] `useTokenCreate.ts` → Implementado
- [ ] `useTokenActions.ts` → Implementado

### Fase 3 Deliverables:
- [ ] `tests/token-manager/*.bankrun.ts`
- [ ] `tests/identity-verifier/*.bankrun.ts`
- [ ] `tests/compliance-hook-refactor/*.bankrun.ts`

### Fase 4 Deliverables:
- [ ] `tests/integration/flow-*.ts`
- [ ] Component tests

### Fase 5 Deliverables:
- [ ] `README.md` → Actualizado
- [ ] `HOOKS_IMPLEMENTATION.md`
- [ ] `CONFIGURATION_GUIDE.md`
- [ ] Commits descriptivos

---

**Estado de Fase Actual:** ⏳ Fase 0 - Listo para implementación  
**Commit Previo:** eb352f8  
**Siguiente Commit:** Pendiente
