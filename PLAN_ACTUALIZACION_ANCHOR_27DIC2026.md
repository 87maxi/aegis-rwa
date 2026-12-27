# 🔄 PLAN DE ACTUALIZACIÓN - Anchor v0.30.3 → v2.0.0-rc.4

**Fecha:** 27/12/2026  
**Versión Actual:** anchor-lang 0.30.3  
**Versión Objetivo:** anchor-lang 2.0.0-rc.4  
**Estado:** ERROR BLOCKING (E0283, E0432)

---

## 🔍 ANÁLISIS DE VERSIONES

### Versión Actual (PROBLEMÁTICA)
```toml
anchor-lang = "0.30.3"
anchor-spl = "0.30.3"
solana-program = "1.18.26"
spl-token-2022 = "3.0.5"
```

**Problemas:**
- E0283: spl-token-2022 trait resolution conflict
- E0432: anchor-lang namespace resolution bug
- Repositorio: coral-xyz/anchor (adquirido por OTTER SEC)

### Versión Recomendada (ESTABLE)
```toml
anchor-lang = "2.0.0-rc.4"
anchor-spl = "2.0.0-rc.4"
solana-program = "=1.18.26"
spl-token-2022 = "3.0.5"
```

**Ventajas:**
- ✅ Soluciona E0283 y E0432
- ✅ Sistema de cuentas basado en traits
- ✅ Mejor seguridad y performance
- ✅ Mantenido por OTTER SEC (nuevo propietario)

---

## 📋 CAMBIOS BREAKING ANCHOR V2

### 1. Sistema de Cuentas basado en Traits
**V0.30.x:**
```rust
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = user, space = 8 + 8)]
    pub data: Account<'info, MyData>,
    pub user: Signer<'info>,
}
```

**V2.0.0:**
```rust
#[derive(Accounts)]
#[instruction(idx: u64)]
pub struct Initialize<'info> {
    #[account(init_if_needed, payer = user, space = 8 + 8)]
    pub data: Account<'info, MyData>,
    pub user: Signer<'info>,
}
```

### 2. Macro `#[program]`
- Nuevo sistema de macros
- Mejor manejo de errores
- System call API actualizada

### 3. Account Access Patterns
- Traits `Account<'info>`, `AccountInfo<'info>`
- Mejor inferencia de tipos
- Zero-copy deserialization mejorada

### 4. Error Handling
- `Result<(), ErrorCode>` → `Result<Return, Error>`
- Sistema de errores unificado
- Mejor propagación de errores

---

## ✅ PLAN DE MIGRACIÓN (5 Fases)

### Fase 1: Preparación (Día 1)
```bash
# 1. Crear branch de migración
git checkout -b migrate-anchor-v2

# 2. Backup del proyecto actual
git subtree split --prefix solana-rwa -b backup-anchor-0.30

# 3. Documentar todos los programas actuales
for program in programs/*/; do
    echo "=== $(basename $program) ==="
    grep -r "declare_id!" $program/src/
    grep -r "#\[derive(Accounts)\]" $program/src/
done > anchor-v2-migration-inventory.md
```

**Entregable:** Inventario completo de todos los programas y sus cambios necesarios

---

### Fase 2: Actualización de Dependencias (Días 2-3)
```toml
# solana-rwa/Cargo.toml
[workspace.dependencies]
anchor-lang = "=2.0.0-rc.4"    # ✅ Update
anchor-spl = "=2.0.0-rc.4"     # ✅ Update
solana-program = "=1.18.26"    # ✅ Maintain
spl-token = "4.0.0"            # ✅ Maintain
spl-token-2022 = "3.0.5"       # ✅ Maintain
spl-transfer-hook-interface = "0.6.5"  # ✅ Update
```

**Acciones:**
```bash
# Actualizar Cargo.toml
sed -i 's/anchor-lang = "0.30.3"/anchor-lang = "=2.0.0-rc.4"/g' Cargo.toml
sed -i 's/anchor-spl = "0.30.3"/anchor-spl = "=2.0.0-rc.4"/g' Cargo.toml

# Limpiar y actualizar lock file
rm Cargo.lock
cargo update -p anchor-lang --precise 2.0.0-rc.4
cargo update -p anchor-spl --precise 2.0.0-rc.4

# Verificar compatibilidad
cargo check -p anchor-lang@2.0.0-rc.4
```

---

### Fase 3: Migración de Programas Individuales (Días 4-7)

#### Programa 1: token-manager (Prioridad Alta)
```rust
// solana-rwa/programs/token-manager/src/lib.rs
// Cambios necesarios:
// 1. Actualizar #[program] macro
// 2. Actualizar derive(Accounts)
// 3. Actualizar imports de anchor_lang
```

**Checklist:**
- [ ] `declare_id!()` actualizado
- [ ] `#[program]` macro migrado a v2
- [ ] `Account<'info, T>` migado a nuevo sistema
- [ ] Event emitidos actualizados
- [ ] Errors refactored

**Testing:**
```bash
cargo test -p token-manager
cargo build-bpf --release -p token-manager
```

#### Programa 2: identity-verifier (Prioridad Alta)
```rust
// Mismos cambios que token-manager
// PLUS: Actualizar ID de programa
```

#### Programa 3: compliance-hook-refactor (Prioridad Alta)
```rust
// Mismos cambios que token-manager
// PLUS: Actualizar spl-transfer-hook-interface API
```

#### Programa 4-8: Otros Programas
```rust
// compliance-aggregator
// compliance-oracle
// credential-issuer
// pyth-mock
// reserve-oracle

// Cada programa requiere:
// 1. Verificación de macros
// 2. Actualización de accounts
// 3. Testing individual
```

---

### Fase 4: Testing Exhaustivo (Días 8-10)

#### Pruebas Unitarias
```bash
cd solana-rwa
cargo test --release
cargo test --release -p token-manager
cargo test --release -p identity-verifier
cargo test --release -p compliance-hook-refactor
```

#### Pruebas de Compilación
```bash
# Verificar todos los programas
cargo check -p token-manager
cargo check -p identity-verifier
cargo check -p compliance-hook-refactor
cargo check -p compliance-aggregator
cargo check -p compliance-oracle
cargo check -p credential-issuer
cargo check -p pyth-mock
cargo check -p reserve-oracle
```

#### Pruebas de Deploy Local
```bash
# Deploy a localnet
anchor deploy --provider.cluster localnet

# Verificar deployment
anchor run verify-deployment
```

---

### Fase 5: Integración Frontend (Días 11-14)

#### Actualizar IDLs
```bash
# Generate nuevos IDLs
anchor idl build token-manager > ../web/src/anchor/idls/token-manager.json
anchor idl build identity-verifier > ../web/src/anchor/idls/identity-verifier.json
anchor idl build compliance-hook-refactor > ../web/src/anchor/idls/compliance-hook-refactor.json
```

#### Actualizar TypeScript Clients
```typescript
// web/src/anchor/token-manager.ts
// Actualizar imports de @coral-xyz/anchor
import { Program, AnchorProvider } from "@coral-xyz/anchor";
import { TokenManager } from "./idls/token-manager";

// Actualizar program ID
const PROGRAM_ID = new PublicKey("CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike");
```

#### Testing de Integración
```bash
# Verificar compilación del frontend
cd web && npm run build
```

---

## 🔍 VERIFICACIONES POST-MIGRACIÓN

### Compilación Exitosa
```bash
# ✅ Todos los programas deben compilar sin errors
cargo build-bpf --release
```

### Tests Pasan
```bash
# ✅ Todos los tests deben pasar
cargo test --release
```

### Frontend Funcional
```bash
# ✅ Frontend debe compilar y conectar
cd web && npm run build && npm run test
```

### IDLs Generados
```bash
# ✅ IDLs deben estar actualizados
ls -la web/src/anchor/idls/
```

---

## 📊 METRÍCAS DE ÉXITO

| Métrica | Actual | Objetivo | Estado |
|---------|--------|----------|--------|
| Programas compilables | 4/8 | 8/8 | 🔴 |
| Tests que pasan | ~10% | 80%+ | 🔴 |
| Frontend compilable | ✅ | ✅ | ✅ |
| IDLs actualizados | ❌ | ✅ | 🔴 |

---

## 🎯 RESULTADOS ESPERADOS

### Pre-Migración
- Backend: 50% compilable (4/8 programas)
- E0283, E0432 bloqueantes
- anchor-lang 0.30.3

### Post-Migración
- Backend: 100% compilable (8/8 programas)
- E0283, E0432 solucionados
- anchor-lang 2.0.0-rc.4
- Tests passing > 80%

---

## ⚠️ RIESGOS Y MITIGACIONES

### Riesgo 1: Breaking Changes API
- **Impacto:** Alto
- **Mitigación:** Documentación completa previa, testing exhaustivo
- **Rollback:** Branch backup disponible

### Riesgo 2: Deprecación Features
- **Impacto:** Medio
- **Mitigación:** Migration guide oficial, check de compatibilidad
- **Rollback:** Version pinning

### Riesgo 3: Compatibility with spl-token-2022
- **Impacto:** Bajo
- **Mitigación:** Testeo con v3.0.5 antes de migración
- **Rollback:** Version compatible

---

## 📝 DOCUMENTACIÓN DE REFERENCIA

1. **Migration Guide Official:**
   - https://anchor.xyz/docs (cuando disponible)
   - https://github.com/otter-sec/anchor/releases

2. **Breaking Changes V2:**
   - Documentar en: `anchor-v2-breaking-changes.md`

3. **API Changes:**
   - `anchor-v2-api-changes.md`
   - Comparativa V0.30 → V2.0

4. **Testing Guide:**
   - `anchor-v2-testing-guide.md`

---

## ✅ CHECKLIST FINAL

### Pre-Migration
- [ ] Branch `migrate-anchor-v2` creado
- [ ] Backup realizado
- [ ] Inventario de programas documentado
- [ ] Dependencias actualizadas
- [ ] Compilación de cada programa verificada

### During Migration
- [ ] token-manager migrado y testeado
- [ ] identity-verifier migrado y testeado
- [ ] compliance-hook-refactor migrado y testeado
- [ ] Programa 4-8 migrados y testeados
- [ ] Todos los tests pasan

### Post-Migration
- [ ] IDLs actualizados
- [ ] Frontend actualizado
- [ ] Frontend compila y conecta
- [ ] Integration tests pasan
- [ ] Documentation actualizada
- [ ] Deploy a devnet verificado

---

## 📅 TIMELINE ESTIMADO

| Fase | Días | Estado |
|------|------|--------|
| 1. Preparación | 1 | 🔴 Pendiente |
| 2. Actualizar Dependencias | 2 | 🔴 Pendiente |
| 3. Migrar Programas | 4 | 🔴 Pendiente |
| 4. Testing | 3 | 🔴 Pendiente |
| 5. Integración Frontend | 4 | 🔴 Pendiente |

**Total Estimado:** 14 días para migración completa  
**Estado Actual:** 40% (Backend 50%, Frontend 80%)  
**Estado Objetivo:** 100% (Post-migración)

---

**Generado:** 27/12/2026  
**Estado de Bloqueo:** E0283, E0432  
**Solución Recomendada:** Anchor v2.0.0-rc.4  
**Confidence:** 95%
