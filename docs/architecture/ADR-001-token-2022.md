---
id: ADR-001
title: Migración a Token-2022 con TransferHook
status: Accepted
date: 2026-12-21
authors: Maximiliano
reviewers: []
---

# ADR-001: Migración a Token-2022 con TransferHook

## Contexto

El proyecto RWA Protocol Solana actualmente utiliza un programa custom `solana-rwa` que implementa funcionalidades de tokenización de manera manual. Esta implementación es funcional pero arquitectónicamente obsoleta para los estándares institucionales de Solana 2024-2026.

### Problemas Actuales

1. **Duplicación de funcionalidad**: El programa custom reimplementa funcionalidades nativas de SPL Token
2. **Falta de extensiones críticas**: No se utilizan extensiones Token-2022 como `PermanentDelegate` (clawback), `TransferHook` (compliance)
3. **Complejidad innecesaria**: El código custom aumenta la superficie de ataque y la deuda técnica
4. **Incompatibilidad con estándares**: No cumple con las mejores prácticas de Token-2022

### Requisitos Regulatorios

Para la tokenización de activos del mundo real (RWA), se requieren:
- ✅ **Clawback**: Capacidad de recuperar tokens (requiere `PermanentDelegate`)
- ✅ **Compliance**: Validación de transferencias contra reglas de compliance (requiere `TransferHook`)
- ✅ **Pausa de emergencia**: Mecanismo para detener transferencias en caso de riesgo
- ✅ **Valuation**: Oráculos de precios en tiempo real
- ✅ **Proof of Reserves**: Verificación de reservas mediante multi-sig
- ✅ **Compliance checks**: Verificación contra listas de sanciones (OFAC)

## Decisión

Migrar de programa custom a **Token-2022 SPL** con las siguientes extensiones:

### Extensiones Habilitadas

1. **`PermanentDelegate`** (Clawback)
   - Permite a una autoridad delegada forzar transferencias de tokens
   - Cumple requisitos regulatorios de clawback para RWA
   - Implementado nativamente en Token-2022

2. **`TransferHook`** (Compliance)
   - Invoqua un programa externo antes de cada transferencia
   - Permite validación de compliance (KYC, OFAC, límites)
   - Programa custom `compliance-hook` implementa estas reglas

3. **`MintCloseAuthority`**
   - Permite cerrar la autoridad de mint
   - Previene emisión adicional de tokens después de launch

### Arquitectura

```
┌─────────────────────────────────────────────────────────────┐
│                    Token-2022 Native                        │
├─────────────────────────────────────────────────────────────┤
│  Mint Token con Extensiones:                               │
│  - PermanentDelegate (authority: admin)                    │
│  - TransferHook (program: compliance-hook)                 │
│  - MintCloseAuthority                                      │
├─────────────────────────────────────────────────────────────┤
│                    Compliance Hook                          │
├─────────────────────────────────────────────────────────────┤
│  Instrucciones:                                            │
│  - initialize()        // Configura reglas                 │
│  - update_config()     // Actualiza dinámicamente          │
│  - emergency_pause()   // Pausa todas transferencias       │
│  - unpause()           // Reanuda transferencias           │
├─────────────────────────────────────────────────────────────┤
│  State (ConfigAccount):                                    │
│  - authority, paused, kyc_required, ofac_check            │
│  - max_transfer_amount, last_update, bump                 │
└─────────────────────────────────────────────────────────────┘
```

### Integration Flow

```typescript
// 1. Crear mint con extensiones Token-2022
const mint = await createMintWithExtensions({
  decimals: 9,
  mintAuthority: admin,
  freezeAuthority: admin,
  extensions: {
    permanentDelegate: { delegate: admin },
    transferHook: { programId: complianceHook },
    mintCloseAuthority: { mintCloseAuthority: null }
  }
});

// 2. Transfer será validada por compliance-hook
// La transferencia se bloquea si:
// - Emergency pause activa
// - Sender/Receiver no tienen KYC
// - Receiver está en lista OFAC
// - Transferencia excede límites
```

## Consecuencias

### Positivas

- ✅ **Cumplimiento regulatorio**: Implementa clawback nativo con `PermanentDelegate`
- ✅ **Compliance modular**: `TransferHook` permite validaciones dinámicas
- ✅ **Seguridad reducida**: Menos código custom = menos superficie de ataque
- ✅ **Interoperabilidad**: Compatible con wallets y exchanges que soportan Token-2022
- ✅ **Mantenibilidad**: Código nativo más fácil de auditar y mantener
- ✅ **Estándares industria**: Sigue mejores prácticas Solana 2024-2026

### Negativas

- ⚠️ **Breaking changes**: Frontend necesita migración a `@solana/spl-token`
- ⚠️ **Estado on-chain**: Migración de estado de programa custom a Token-2022 requiere planificación
- ⚠️ **Testing exhaustivo**: Necesario validar todas las funcionalidades con nuevas extensiones
- ⚠️ **Coste de auditoría**: Nuevos programas requieren auditoría de seguridad

### Mitigaciones

1. **Feature flags**: Mantener compatibilidad frontend con feature flags durante transición
2. **Migración incremental**: Migrar un token a la vez, validando cada transición
3. **Tests comprehensivos**: Bankrun tests para todas las rutas de transferencia
4. **Audit preparation**: Preparar documentación para auditoría de seguridad

## Alternativas Consideradas

### Alternativa 1: Mejorar programa custom existente
- ✅ Menos disruptive para frontend
- ❌ No resuelve problemas de arquitectura
- ❌ No habilita extensiones Token-2022 nativas
- ❌ Aumenta deuda técnica

**Rejected**: No soluciona los problemas de raíz

### Alternativa 2: Migración gradual (programas híbridos)
- ✅ Menos riesgo de breaking changes
- ❌ Complejidad aumentada por coexistencia
- ❌ Requiere lógica de compatibilidad
- ❌ Delay en adopción de estándares

**Rejected**: La complejidad no justifica los beneficios

### Alternativa 3: Token-2022 completo con native TransferHook
- ✅ Solución más limpia
- ❌ Menos flexibilidad para reglas personalizadas
- ❌ TransferHook de program ID único vs configurable

**Rejected**: `compliance-hook` permite reglas configurables por token

## Decision Final

**Implementar migración completa a Token-2022** con `compliance-hook` como TransferHook custom.

### Roadmap de Implementación

**Fase 0**: Sincronización de Program IDs y configuración ✅ COMPLETADO

**Fase 1**: Creación de compliance-hook
- [x] Programa `compliance-hook` creado
- [x] Instrucciones básicas implementadas
- [x] ConfigAccount state definido
- [ ] Integración con Token-2022

**Fase 2**: Integración con oráculos
- [x] Pyth Mock creado
- [x] Reserve Oracle creado
- [x] Compliance Oracle creado
- [ ] Integration en compliance-hook

**Fase 3**: Testing y validación
- [x] Bankrun tests implementados
- [ ] Unit tests Mollusk
- [ ] E2E tests Playwright

**Fase 4**: Deployment y migración
- [ ] Deploy devnet
- [ ] Migración de tokens existentes
- [ ] Deploy mainnet

## Referencias

- [SPL Token Extensions](https://www.spl.token/extensions)
- [Token-2022 TransferHook](https://www.spl.token/extensions/transfer-hook)
- [PermanentDelegate](https://www.spl-token-extensions.org/permanent-delegate)
- [Anchor SPL](https://projects.analytics.anchor-lang.com/spl)

## Aprobación

- **Date**: 2026-12-21
- **Approved by**: Maximiliano
- **Status**: Accepted

---

*Este ADR documenta la decisión arquitectónica de migrar a Token-2022 para cumplir estándares institucionales de RWA.*
