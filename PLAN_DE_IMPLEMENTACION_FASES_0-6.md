# 📋 PLAN DE IMPLEMENTACIÓN - AEGIS RWA
## Fase 0-6: Generación de IDLs, Clients y Tests con Codama y Mollusk

**Fecha:** 29 de Diciembre de 2026  
**Estado Actual:** 🟠 70% completado (backend Rust OK, frontend con placeholders)  
**Objetivo:** Completar 100% de implementación con IDLs generados y tests automatizados

---

## 📊 PROBLEMAS IDENTIFICADOS

### 🔴 CRÍTICOS (Bloqueantes)

1. **Falta de IDLs generados**
   - `target/idl/` no existe en el repositorio
   - Todos los hooks frontend refieren a IDLs inexistentes
   - Error de build: Cannot import IDL that doesn't exist

2. **Hooks frontend sin implementación real**
   - 71 marcadores TODO/placeholder en hooks
   - Todas las transacciones son stubs sin funcionalidad real
   - Bloqueo: `Implementation pending - see token-manager IDL`

3. **Tests inactivos por falta de IDLs**
   - `tests/idl-consistency.ts` requiere IDLs en `target/idl/`
   - Tests de Mollusk no pueden ejecutarse sin programas compilados

### 🟠 ALTO PRIORIDAD

4. **Configuración de herramientas faltante**
   - Codama: Configuración básica pero sin integración completa
   - Mollusk: No instalado ni configurado
   - Scripts de generación incompletos

5. **Consistencia entre Rust y TypeScript**
   - Instruction names no validados automáticamente
   - Account fields no verificados contra Rust source
   - Event schemas no sincronizados

---

## 🎯 FASE 0: CONFIGURACIÓN DE HERRAMIENTAS

### Objetivo
Configurar Codama y Mollusk para generación de IDLs y tests automatizados.

### Tareas
1. Instalar Codama globalmente
2. Instalar Mollusk para testing en anchor
3. Configurar scripts de build
4. Verificar compatibilidad con Rust Nightly

### Criterios de Aceptación
- [ ] Codama instalado y funcionando: `codama --version`
- [ ] Mollusk configurado en Anchor.toml
- [ ] Scripts de build ejecutan sin errores
- [ ] Dependencias workspaceCargo.lock actualizadas

### Archivos a Modificar
- `solana-rwa/Anchor.toml` - Agregar Mollusk configuration
- `package.json` (root) - Agregar devDependencies
- `scripts/generate-clients.sh` - Mejorar flujo de generación

---

## 🎯 FASE 1: GENERACIÓN DE IDLS CON CODAMA

### Objetivo
Generar IDLs para todos los programas Anchor usando Codama.

### Programas a procesar
1. `token-manager` (refactorizado, funcional)
2. `identity-verifier` (refactorizado, funcional)
3. `compliance-hook-refactor` (refactorizado, funcional)
4. `compliance-aggregator` (legacy, documentado)
5. `compliance-oracle` (legacy, documentado)
6. `credential-issuer` (legacy, documentado)
7. `pyth-mock` (test fixture, documentado)
8. `reserve-oracle` (legacy, documentado)
9. `aegis-ibc-receiver` (FASE 2, funcional)
10. `proof-of-reserves` (FASE 3, funcional)

### Criterios de Aceptación
- [ ] `target/idl/token_manager.json` - 6 instrucciones, 3 accounts, 5 events
- [ ] `target/idl/identity_verifier.json` - 4 instrucciones, 1 account, 4 events
- [ ] `target/idl/compliance_hook_refactor.json` - 4 instrucciones, 1 account, 4 events
- [ ] Todos los IDLs validados con schema de Anchor
- [ ] IDLs commitados en repo para reproducibilidad

### Archivos a Generar
```
solana-rwa/target/idl/
├── token_manager.json
├── identity_verifier.json
├── compliance_hook_refactor.json
├── compliance_aggregator.json
├── compliance_oracle.json
├── credential_issuer.json
├── pyth_mock.json
├── reserve_oracle.json
├── aegis_ibc_receiver.json
└── proof_of_reserves.json
```

---

## 🎯 FASE 2: GENERACIÓN OF CLIENTS TYPESCRIPT CON CODAMA

### Objetivo
Generar clients TypeScript tipados automáticamente desde IDLs.

### Configuración Codama
- Output: `web/src/anchor/generated/`
- Estructura por programa
- Type definitions exportadas

### Criterios de Aceptación
- [ ] `web/src/anchor/generated/token-manager/` con types exports
- [ ] `web/src/anchor/generated/identity-verifier/` con types exports
- [ ] `web/src/anchor/generated/compliance-hook-refactor/` con types exports
- [ ] Type-check pasa en frontend: `pnpm type-check`
- [ ] No breaking changes en imports existentes

### Archivos a Generar
```
web/src/anchor/generated/
├── token-manager/
│   ├── index.ts
│   ├── types.ts
│   └── instructions.ts
├── identity-verifier/
│   ├── index.ts
│   ├── types.ts
│   └── instructions.ts
├── compliance-hook-refactor/
│   ├── index.ts
│   ├── types.ts
│   └── instructions.ts
└── ... (para cada programa)
```

---

## 🎯 FASE 3: CREACIÓN DE TESTS CON MOLLUSK

### Objetivo
Crear suite de tests automatizados para todos los programas.

### Tests por Programa

#### token-manager
- [ ] `test_token_manager.ts` - Mint, Burn, Freeze, Unfreeze
- [ ] `test_token_manager_security.ts` - Authority checks, PDA enforcement

#### identity-verifier
- [ ] `test_identity_verifier.ts` - UpdateRoot, VerifyProof, GetRoot
- [ ] `test_identity_verifier_security.ts` - Bump seeds, Update interval

#### compliance-hook-refactor
- [ ] `test_compliance_hook_refactor.ts` - Initialize, UpdateConfig, Pause
- [ ] `test_compliance_hook_security.ts` - Authority validation, Account constraints

#### aegis-ibc-receiver (FASE 2)
- [ ] `test_ibc_receiver.ts` - ReceiveAttestation, UpdateMerkleRoot
- [ ] `test_ibc_security.ts` - Signature validation, Cross-chain auth

#### proof-of-reserves (FASE 3)
- [ ] `test_proof_of_reserves.ts` - SubmitAttestation, ApproveAttestation
- [ ] `test_por_security.ts` - Quorum validation, Health checks

### Criterios de Aceptación
- [ ] Todas las test files en `solana-rwa/tests/`
- [ ] Tests ejecutan con: `anchor run test-mollusk`
- [ ] Coverage > 80% para programas críticos
- [ ] Tests pasan en localnet y surfpool

---

## 🎯 FASE 4: IMPLEMENTACIÓN DE HOOKS FRONTEND

### Objetivo
Reemplazar todos los placeholders con implementación real usando IDLs generados.

### Hooks a Implementar

#### useTokenTransfer
**Estado actual:** Placeholder (líneas 90-96)
**Problema:** No usa token-manager IDL
**Implementación:**
```typescript
const program = anchor.Program.at(
  PROGRAM_IDS[network].tokenManager,
  provider
);

await program.methods
  .transferTokens(source, destination, amount)
  .accounts({
    mint,
    source,
    destination,
    authority: publicKey,
  })
  .rpc();
```

#### useTokenMint
**Estado actual:** Placeholder (líneas 80-91)
**Implementación similar con mintTokens**

#### useTokenFreeze
**Estado actual:** Placeholder (líneas 79-91)
**Implementación usando @solana/spl-token native freeze**

#### useComplianceActions
**Estado actual:** TODOs en líneas 63-177
**Implementación con compliance-hook-refactor IDL**

#### useIdentityActions
**Estado actual:** Mixto (verifyImplemented OK, register como placeholder)
**Mantener verifyProof, mejorar register con Web3.js**

### Criterios de Aceptación
- [ ] 0 marcadores TODO/placeholder en hooks
- [ ] Type-check pasa sin warnings de implementación faltante
- [ ] Hooks testeados con componentes React
- [ ] Transacciones reales pasan en testnet

---

## 🎯 FASE 5: EJECUCIÓN DE SUITE DE TESTS

### Objetivo
Ejecutar todos los tests y verificar consistencia completa.

### Test Suites
1. **Mollusk tests** (Rust programs)
2. **IDL consistency tests** (Rust vs TypeScript)
3. **API consistency tests** (Frontend hooks)
4. **Frontend integration tests**

### Scripts
```bash
# Compile programs
anchor build

# Generate IDLs
codama --config codama.json

# Run Mollusk tests
anchor run test-mollusk

# Run IDL consistency tests
yarn test tests/idl-consistency.ts

# Run frontend tests
pnpm test
```

### Criterios de Aceptación
- [ ] 100% tests passam (Mollusk + IDL + Frontend)
- [ ] IDL consistency: Instrucciones coincidentes Rust/TS
- [ ] Account schemas coinciden en Rust e IDL
- [ ] Event schemas sincronizados
- [ ] Coverage report > 80%

---

## 🎯 FASE 6: DOCUMENTACIÓN Y COMMITS

### Objetivo
Crear commits descriptivos y documentación actualizada.

### Commits Esperados
1. `FEAT: Configurar Codama y Mollusk`
2. `FEAT: Generar IDLs para 10 programas con Codama`
3. `FEAT: Generar clients TypeScript tipados con Codama`
4. `FEAT: Implementar tests Mollusk para programas críticos`
5. `FEAT: Implementar hooks frontend con IDLs generados`
6. `TEST: Suite completa de tests pasando`
7. `DOCS: Actualizar README y guía de desarrollo`

### Criterios de Aceptación
- [ ] Cada commit con mensaje descriptivo
- [ ] Body de commit detalla problemas resueltos
- [ ] BREAKING changes explicados
- [ ] Testing procedures documentados

---

## 📈 MÉTRICAS DE ÉXITO

| Métrica | Estado Actual | Objetivo |
|---------|---------------|----------|
| IDLs generados | 0 | 10 programas |
| Hooks implementados | 10/18 | 18/18 |
| Marcadores TODO | 71 | 0 |
| Tests Mollusk | 0 | 10 suites |
| Coverage | N/A | >80% |
| Type-check errors | 0 | 0 |
| Tests passing | 0 | 100% |

---

## 🚀 ORDEN DE IMPLEMENTACIÓN

### Jerarquía de Dependencias
```
Fase 0 (Herramientas)
    ↓
Fase 1 (IDLs)
    ↓
Fase 2 (Clients TS)
    ↓
Fase 3 (Tests Rust)
    ↓
Fase 4 (Hooks Frontend)
    ↓
Fase 5 (Tests Integration)
    ↓
Fase 6 (Documentation)
```

### Reglas de Implementación
1. **No romper backward compatibility** - Mantener IDs existentes
2. **Testing primero** - Test-driven development
3. **Type safety** - Generar types primero, implementar después
4. **Documentación continua** - Actualizar docs durante implementación
5. **Commits atómicos** - Cada commit una funcionalidad completa

---

## 🔧 HERRAMIENTAS Y DEPENDENCIAS

### NPM Packages
```json
{
  "devDependencies": {
    "codama": "^1.0.0",
    "@codama/renderers-js": "^1.0.0",
    "@codama/renderers-rust": "^1.0.0",
    "mollusk": "^0.1.0",
    "@mollusk/prelude": "^0.1.0"
  }
}
```

### Scripts de Build
```bash
# Generar IDLs
pnpm generate-idls

# Generar clients
pnpm generate-clients

# Ejecutar tests
pnpm test:mollusk
pnpm test:consistency
pnpm test:frontend
```

---

## ⚠️ RIESGOS Y MITIGACIONES

| Riesgo | Impacto | Mitigación |
|--------|---------|------------|
| Codama no soporta Anchor 0.30 | Alto | Patch o usar `anchor idl build` temporal |
| Mollusk incompatibilidad | Medio | Usar Bankrun como alternativa |
| Breaking changes en IDL | Medio | Versionar IDLs, mantener legacy |
| Tests lentos en CI | Bajo | Parallelización, caching |
| Rust Nightly breaking | Crítico | Freeze Rust version en docs |

---

## 📝 NOTA FINAL

Este plan aborda los problemas críticos identificados en la auditoría:
1. **Generación de IDLs** - Soluciona problema de transacciones no implementadas
2. **Clients TypeScript** - Provee type safety para hooks frontend
3. **Tests Mollusk** - Asegura calidad y detección temprana de bugs
4. **Hooks implementados** - Completa funcionalidad del frontend

La implementación sigue un orden jerárquico evolutivo donde cada fase depende de la anterior, garantizando estabilidad y compatibilidad.
