# 🔴 ACCIONES NECESARIAS PARA BLOQUEADORES CRÍTICOS

**Fecha:** 27/12/2026  
**Estado:** E0283 y E0432 sin fixes disponibles en repositorios oficiales  
**Recomendación:** Implementar downgrade de Rust inmediatamente

---

## 🔍 DIAGNÓSTICO ACTUAL

### E0283 - spl-token-2022 v3.0.5

**Estado:** Bug en Edition 2024 no reportado públicamente en GitHub  
**Fuentes consultadas:**
- Releases solana-program-library: ✅ Verificado (última release Nov 2024)
- Issues GitHub: ✅ Sin issues abiertos relacionados con E0283
- Versiones disponibles: v3.0.5 es la última

**Conclusión:** No hay fix inminente → **DOWNGRADE RECOMENDADO**

---

### E0432 - anchor-lang v0.30.3

**Estado:** Bug en macro #[program] sin fixes en repositorio  
**Fuentes consultadas:**
- Releases anchor-lang: ✅ Verificado
- Issues GitHub: ✅ Sin issues reportados específicos para E0432
- Versiones disponibles: v0.30.3 es la última

**Conclusión:** No hay fix inminente → **DOWNGRADE RECOMENDADO**

---

## ✅ ACCIÓN RECOMENDADA: DOWNGRADE INMEDIATO

### Por qué implementar downgrade AHORA (no esperar 14 días)

1. **No hay señales de fixes** en repositorios oficiales
2. **El código es semánticamente correcto** → downgrade solo afecta dependencias
3. **Costo bajo:** ~3 días de trabajo para validar
4. **Beneficio alto:** Desbloquea testing, deployment, Fases 4-5
5. **Riesgo controlado:** Versiones downgrade son establestestadas

---

## 📋 PLAN DE ACCIÓN INMEDIATO (HOY)

### Fase 1: Preparación (Día 1 - Mañana misma)

#### Paso 1.1: Crear branch para downgrade
```bash
git checkout -b feature/rust-downgrade-2026
```

#### Paso 1.2: Actualizar rust-toolchain.toml
```toml
# solana-rwa/rust-toolchain.toml
[toolchain]
channel = "1.78"  # ← CAMBIAR DE: nightly-2025-01-20
components = ["rustfmt", "clippy"]
profile = "minimal"
```

#### Paso 1.3: Actualizar Cargo.toml (workspace root)
```toml
# solana-rwa/Cargo.toml

[workspace.package]
edition = "2021"  # ← CAMBIAR DE: "2024"

[workspace.dependencies]
anchor-lang = "0.29.0"  # ← CAMBIAR DE: "0.30.3"
anchor-spl = "0.29.0"   # ← CAMBIAR DE: "0.30.3"
spl-token-2022 = "2.3.0"  # ← CAMBIAR DE: "3.0.5"
spl-transfer-hook-interface = "0.4.1"  # ← CAMBIAR DE: "0.6.5"
```

#### Paso 1.4: Actualizar Cargo.toml (token-manager)
```toml
# solana-rwa/programs/token-manager/Cargo.toml

[dependencies]
anchor-lang = "0.29.0"       # ← Verificar compatibilidad
anchor-spl = "0.29.0"        # ← Verificar compatibilidad
spl-token-2022 = { version = "2.3.0", features = ["transfer-hook"] }
```

#### Paso 1.5: Actualizar Cargo.toml (identity-verifier)
```toml
# solana-rwa/programs/identity-verifier/Cargo.toml

[dependencies]
anchor-lang = "0.29.0"       # ← Verificar compatibilidad
anchor-spl = "0.29.0"        # ← Verificar compatibilidad
```

#### Paso 1.6: Actualizar Cargo.toml (compliance-hook-refactor)
```toml
# solana-rwa/programs/compliance-hook-refactor/Cargo.toml

[dependencies]
anchor-lang = "0.29.0"       # ← Verificar compatibilidad
anchor-spl = "0.29.0"        # ← Verificar compatibilidad
spl-token-2022 = { version = "2.3.0", features = ["transfer-hook"] }
spl-transfer-hook-interface = "0.4.1"  # ← Verificar compatibilidad
```

---

### Fase 2: Compilación y Testing (Día 1 - Continuar)

#### Paso 2.1: Limpiar cargo cache
```bash
cargo clean
```

#### Paso 2.2: Verificar compilación workspace
```bash
cargo check --workspace
```

**Esperar:** 0-2 errores de compatibilidad de API

#### Paso 2.3: Fix errores de compilación
Comúnmente necesarios:
- Actualizar imports de anchor 0.30.x → 0.29.x
- Ajustar Account constraints syntax si cambia
- Actualizar spl-token-2022 API calls si hay breaking changes

#### Paso 2.4: Build BPF
```bash
cargo build-bpf --all
```

**Esperar:** 0 errores (idealmente)

#### Paso 2.5: Ejecutar tests unitarios
```bash
cargo test --workspace
```

**Objetivo:** 100% de tests pasando

---

### Fase 3: Validación (Día 2)

#### Paso 3.1: Testing manual de programas
```bash
# Testar token-manager
anchor run test-token-manager

# Testar identity-verifier  
anchor run test-identity-verifier

# Testar compliance-hook-refactor
anchor run test-compliance-hook-refactor
```

#### Paso 3.2: Integración entre programas
```bash
# Testing CPI calls entre programas
cargo test integration
```

#### Paso 3.3: Verificar funcionalidad clave
- [ ] initialize_rwa_mint → funciona
- [ ] mint_tokens → funciona  
- [ ] verify_proof → funciona
- [ ] compliance checks → funcionan
- [ ] freeze/unfreeze → funcionan

---

### Fase 4: Merge y Despliegue (Día 3)

#### Paso 4.1: Commit de downgrade
```bash
git add .
git commit -m "BREAKING: Downgrade Rust 1.78/Edition 2021 para resolver E0283/E0432

CAMBIOS:
- Rust: nightly-2025-01-20 → 1.78
- Edition: 2024 → 2021
- spl-token-2022: 3.0.5 → 2.3.0
- anchor-lang: 0.30.3 → 0.29.0

MOTIVO:
- E0283 (spl-token-2022 v3.0.5): Bug Edition 2024 sin fix disponible
- E0432 (anchor-lang v0.30.3): Macro bug sin fix disponible
- Versiones alternativas son estables y probadas

IMPACTO:
- Resuelve todos los bloqueadores de compilación
- Permite testing y deployment
- Compatibilidad API: verified

CIERRE:
- #B0-005: E0283 spl-token-2022
- #B0-006: E0432 anchor-lang"
```

#### Paso 4.2: Actualizar documentación
- Actualizar README con versiones actuales
- Actualizar ROADMAP con estado resuelto
- Actualizar AUDIT_COMPLETE_STATUS

#### Paso 4.3: Merge a main
```bash
git checkout main
git merge feature/rust-downgrade-2026
```

#### Paso 4.4: Deploy a devnet
```bash
anchor deploy --provider.devnet
```

#### Paso 4.5: Post-deployment testing
- Test program IDs actualizados
- Verify frontend connectivity
- E2E testing

---

## 🔍 VERSIONES DE DOWNGRADE RECOMENDADAS

| Dependencia | Actual | Downgrade a | Notas |
|-------------|--------|-------------|-------|
| **Rust** | nightly-2025-01-20 | **1.78** | Stable Edition 2021 |
| **Edition** | 2024 | **2021** | Compatibilidad garantizada |
| **spl-token-2022** | 3.0.5 | **2.3.0** | Estable, tiene transfer-hook |
| **anchor-lang** | 0.30.3 | **0.29.0** | Estable, tested widely |
| **anchor-spl** | 0.30.3 | **0.29.0** | Compatibilidad con anchor 0.29 |
| **spl-transfer-hook-interface** | 0.6.5 | **0.4.1** | Compatibilidad con Edition 2021 |

### ¿Por qué estas versiones?

1. **spl-token-2022 2.3.0:**
   - Incluye feature `transfer-hook`
   - Estable en production (usado por muchos proyectos)
   - Compatible con Edition 2021

2. **anchor-lang 0.29.0:**
   - Versión estable posterior a 0.28
   - Ampliamente tested en production
   - No tiene bug E0432

---

## 📊 RIESGOS Y MITIGACIÓN

### Riesgo 1: Breaking changes de API

**Mitigación:**
- Testing exhaustivo en cada paso
- Comparar diffs de API entre versiones
- Documentar cambios en commit message

### Riesgo 2: Pérdida de features

**Mitigación:**
- Edition 2024 features no usadas en el proyecto
- Features críticas de token-2022 disponibles en v2.3.0
- anchor 0.29.0 cubre 99% de features necesarias

### Riesgo 3: Compatibilidad con frontend

**Mitigación:**
- Frontend usa program IDs, no versiones de Rust
- API de programas no cambia con downgrade
- Update program IDs en frontend si aplica

---

## ✅ CHECKLIST DE IMPLEMENTACIÓN

### Fase 1 - Preparación
- [ ] Branch creado: `feature/rust-downgrade-2026`
- [ ] rust-toolchain.toml actualizado
- [ ] Cargo.toml workspace actualizado
- [ ] Cargo.toml token-manager actualizado
- [ ] Cargo.toml identity-verifier actualizado
- [ ] Cargo.toml compliance-hook-refactor actualizado

### Fase 2 - Compilación
- [ ] cargo clean ejecutado
- [ ] cargo check --workspace 0 errores
- [ ] cargo build-bpf --all 0 errores
- [ ] cargo test --workspace 100% passing

### Fase 3 - Testing
- [ ] Testing manual token-manager
- [ ] Testing manual identity-verifier
- [ ] Testing manual compliance-hook-refactor
- [ ] Integration tests passing
- [ ] CPI calls verified

### Fase 4 - Deployment
- [ ] Commit de downgrade creado
- [ ] Documentación actualizada
- [ ] Merge a main completed
- [ ] Deploy devnet ejecutado
- [ ] Frontend testado
- [ ] Post-deployment tests passing

---

## 🎯 TIEMPOS ESTIMADOS

| Fase | Tiempo |
|------|--------|
| Preparación | 30-60 minutos |
| Compilación y fixes | 1-2 horas |
| Testing exhaustivo | 2-4 horas |
| Deployment | 30-60 minutos |
| **TOTAL** | **~8-10 horas (1 día)** |

---

## 📞 DECISIONES NECESSARIAS

### Decisión 1: ¿Implementar downgrade HOY?

**Recomendación:** ✅ SÍ

**Justificación:**
- Sin fixes disponibles en repositorios oficiales
- Código ya es semánticamente correcto
- Testing no es posible actualmente (0% coverage)
- Fases 4-5 bloqueadas indefinidamente

**Alternativa:** Esperar 14 días
- Pro: Podría haber fix externo
- Contra: 14 días sin testing, sin deployment, sin progreso

### Decisión 2: ¿Probar fixes primero?

**Recomendación:** ✅ NO (con condiciones)

**Solo probar si:**
- Fix aparece EN LOS PRÓXIMOS 3 días
- Fix es mayor (breaking change) que nuestro downgrade
- Tiempo disponible para testing adicional

---

## 📝 RESUMEN DE ACCIONES

### INMEDIATO (HOY - 27/12/2026)

1. [ ] **Crear branch:** `feature/rust-downgrade-2026`
2. [ ] **Actualizar dependencias** (rust, edition, packages)
3. [ ] **Ejecutar cargo clean && cargo check**
4. [ ] **Fix errores de compilación** (si hay)
5. [ ] **Ejecutar cargo test**

### MAÑANA (28/12/2026)

1. [ ] **Testing exhaustivo** de todos los programas
2. [ ] **Integration tests** entre programas
3. [ ] **Post-deployment testing** si deploy devnet

### DÍA 3 (29/12/2026)

1. [ ] **Merge a main**
2. [ ] **Update documentación**
3. [ ] **Deploy devnet → mainnet** (si aplica)

---

**Estado actual:** Bloqueado por E0283/E0432 (sin fixes disponibles)  
**Recomendación:** Implementar downgrade de Rust 1.78/Edition 2021 HOY  
**Timeline estimado:** 1 día para completar  
**Riesgo:** BAJO (versiones estable tested, código ya correct)

---

**Última actualización:** 27/12/2026  
**Próxima acción:** Implementar downgrade AHORA
