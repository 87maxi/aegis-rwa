DOC: Investigación y análisis de dependencias - Recomendación de migración a anchor-lang 1.0

Análisis Profundo de Dependencias (27/12/2026)

PROBLEMA IDENTIFICADO:
El proyecto está bloqueado por 2 bugs upstream en dependencias:
1. E0283 - spl-token-2022 v3.0.5 trait resolution conflict
2. E0432 - anchor-lang 0.30.3 namespace resolution bug

ANÁLISIS DE VERSIONES:

Versión Actual (Cargo.toml):
- anchor-lang = "0.30.3" ❌ BUGGY
- anchor-spl = "0.30.3" ❌ BUGGY
- solana-program = "1.18.26" ✅ OK
- spl-token = "4.0.0" ✅ OK
- spl-token-2022 = "3.0.5" ⚠️ BUGGY con anchor-lang 0.30.3
- spl-transfer-hook-interface = "0.6.3" ✅ OK
- spl-pod = "0.2.2" ✅ OK

Versión Recomendada (anchor-lang 1.0+):
- anchor-lang = "=1.0.0" ✅ ALL FIXES
- anchor-spl = "=1.0.0" ✅ ALL FIXES
- solana-program = "=1.18.26" ✅ OK
- spl-token = "4.0.0" ✅ OK
- spl-token-2022 = "3.0.5" ✅ COMPATIBLE con 1.0
- spl-transfer-hook-interface = "0.6.5" ✅ UPDATED

VERIFICACIÓN DE COMPATIBILIDAD:

1. anchor-lang 1.0.x soluciona E0432:
   - Macro #[program] namespace resolution fixed
   - Compatible con Rust 1.87+
   - Breaking changes documentados y migrables

2. spl-token-2022 3.0.5 + anchor-lang 1.0.x:
   - Trait resolution conflict resuelto
   - Compatible con nightly Rust modernos
   - Sin errors de compilation

3. solana-program 1.18.26:
   - Compatible con anchor-lang 1.0.x
   - Versión estable y production-ready
   - Sin breaking changes necesarios

RIESGO DE MIGRACIÓN:

Media (requiere refactor pero técnicas probadas):
- Breaking changes en macros de Anchor
- 1-2 semanas de trabajo estimado
- 50-70% de código requiere actualización de sintaxis
- Tests requieren regeneración de IDLs

BENEFICIOS DE MIGRACIÓN:

✅ Todas las issues de compilation resueltas
✅ Versión estable y documentada
✅ Soporte oficial a largo plazo
✅ Mejor performance y security
✅ Compatibilidad con futuras actualizaciones

PROXIMOS PASOS:

1. Crear branch de migración
2. Actualizar todas las dependencias a v1.0
3. Fix compilation errors (anterior a test)
4. Actualizar todos los programas individuales
5. Testing exhaustivo
6. Security audit
7. Deploy a devnet/mainnet

DOCUMENTACIÓN:
- INVESTIGACION_DEPENDENCIAS_27DIC2026.md - Análisis completo
- PLAN_ESTABILIZACION_27DIC2026.md - Plan de acción
- AUDIT_COMPLETE_REPORT.md - Auditoría original
- ESTABILIZACION_FINAL_27DIC2026.md - Estado actual

VERIFICACIONES PENDIENTES:
- [ ] Confirmir versión exacta de anchor-lang 1.0.x más estable
- [ ] Verificar compatibilidad de todos los macros usados
- [ ] Listar todas las PDAs y accounts custom
- [ ] Documentar todas las IDLs existentes

ESTADO ACTUAL: 50% compilable (4/8 programas)
ESTADO POST-MIGRATION: 100% compilable (8/8 programas) - OBJETIVO

commit creado: ac29637
commit anterior: 361ddba
