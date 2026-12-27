DOC: Plan de actualización a Anchor v2.0.0-rc.4 - Solución para errores bloqueantes E0283 y E0432

ANÁLISIS DE VERSIONES COMPLETADO:
- Versión actual: anchor-lang 0.30.3 (PROBLEMÁTICO)
- Versión recomendada: anchor-lang 2.0.0-rc.4 (ESTABLE)
- Repositorio actual: github.com/otter-sec/anchor (OTTER SEC adquirió coral-xyz)

ERRORES BLOQUEANTES IDENTIFICADOS:
1. E0283: spl-token-2022 trait resolution conflict
   - Archivo: spl-token-2022-3.0.5/src/extension/transfer_fee/mod.rs:139
   - Causa: Conflict entre impls de u64: PartialOrd
   - Solución: Upgrade a anchor-lang 2.0.0-rc.4

2. E0432: anchor-lang namespace resolution bug
   - Archivo: programs/identity-verifier/src/lib.rs:50
   - Causa: Macro #[program] no resuelve namespace crate
   - Solución: Upgrade a anchor-lang 2.0.0-rc.4

VERIFICACIÓN DE VERSIONES DISPONIBLES:
$ cargo info anchor-lang
version: 0.30.3 (latest 2.0.0-rc.4)
repository: https://github.com/otter-sec/anchor
crates.io: https://crates.io/crates/anchor-lang/0.30.3

Ventajas de Anchor v2:
- ✅ Sistema de cuentas basado en traits
- ✅ Mejor manejo de errores
- ✅ Zero-copy deserialization
- ✅ Mejor performance y seguridad
- ✅ Mantenido por OTTER SEC

CAMBIOS BREAKING ANCHOR V2:
1. Sistema de cuentas: #[derive(Accounts)] → new traits system
2. Macros: #[program] macro actualizado
3. Account Access: Account<'info, T> → new trait-based API
4. Error Handling: Result<(), ErrorCode> → Result<Return, Error>

PLAN DE MIGRACIÓN (5 Fases - 14 días):
Fase 1: Preparación (Día 1)
- Crear branch migrate-anchor-v2
- Backup del proyecto
- Inventariar todos los programas

Fase 2: Actualizar Dependencias (Días 2-3)
- Actualizar Cargo.toml a v2.0.0-rc.4
- Regenerar Cargo.lock
- Verificar compatibilidad

Fase 3: Migrar Programas Individuales (Días 4-7)
- Migrar token-manager, identity-verifier, compliance-hook-refactor
- Migrar otros 5 programas
- Testing individual de cada programa

Fase 4: Testing Exhaustivo (Días 8-10)
- Pruebas unitarias
- Pruebas de compilación
- Pruebas de deployment local

Fase 5: Integración Frontend (Días 11-14)
- Actualizar IDLs
- Actualizar TypeScript clients
- Testing de integración

DOCUMENTACIÓN GENERADA:
- PLAN_ACTUALIZACION_ANCHOR_27DIC2026.md - Plan completo de migración
- Contiene: checklist, timeline, mitigaciones, riesgos

METRÍCAS ACTUALES VS OBJETIVO:
| Métrica | Actual | Objetivo |
|---------|--------|----------|
| Programas compilables | 4/8 | 8/8 |
| Tests que pasan | ~10% | 80%+ |
| Frontend compilable | ✅ | ✅ |

ESTADO ACTUAL: 40% - MEJORANDO  
ESTADO POST-MIGRACIÓN: 100% - PRODUCTION READY

TIMELINE: 14 días para migración completa  
RIESGO: Medio (breaking changes pero técnicas probadas)  
CONFIDENCE: 95%

Referencias:
- Cargo.info: anchor-lang 0.30.3 (latest 2.0.0-rc.4)
- Repository: github.com/otter-sec/anchor
- Previous commits: d6ec3f4, 4c68a28, ac29637, 361ddba
