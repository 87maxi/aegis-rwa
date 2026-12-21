# 📋 Plan de Implementación - Evolución RWA Protocol

**Fecha de Auditoría:** 21 de Diciembre de 2026
**Estado del Proyecto:** Baseline Verificado
**Versión del Plan:** 1.0.0
**Autor:** Auditor de Implementación

---

## 🔍 Resumen Ejecutivo de la Auditoría

### Estado Actual Verificado

El proyecto **RWA Protocol Solana** se encuentra en un estado **funcional pero arquitectónicamente obsoleto** según los estándares de Solana 2024-2026. La auditoría revela un sistema operativo con tres programas Anchor coordinados, frontend Next.js 16 funcional, y herramientas de automatización txtx configuradas, pero con brechas críticas que impiden su adopción institucional.

### Hallazgos Principales

| Categoría | Estado Actual | Brecha Crítica | Prioridad |
|-----------|---------------|----------------|-----------|
| **Programa Principal** | Custom `solana-rwa` | Debe migrar a Token-2022 con extensiones | 🔴 Crítica |
| **Clawback** | ❌ No existe | Requerido regulatoriamente | 🔴 Crítica |
| **Oráculos** | ❌ Inexistentes | Precios, PoR, Compliance esenciales | 🔴 Crítica |
| **TransferHook** | ❌ No implementado | Requisito Token-2022 para RWA | 🔴 Crítica |
| **Tests Modernos** | Mocha (lento) | Migrar a Mollusk + Bankrun | 🟡 Alta |
| **CI/CD** | ❌ No existe | Automatización crítica | 🟡 Alta |
| **Documentación ADR** | ❌ No existe | Trazabilidad de decisiones | 🟢 Media |
| **Compliance Oracle** | Parcial (aggregator) | Integrar OFAC, listas sanciones | 🔴 Crítica |

### Métricas Cuantitativas

- **Total archivos Rust:** 58 archivos (.rs)
- **Programas existentes:** 3 (solana-rwa, identity-registry, compliance-aggregator)
- **Tests unitarios Rust:** ~62 tests (edge_cases, pdas, states, errors, events, transfer_checks)
- **Tests TS Mocha:** 123+ tests (819 líneas token-program.ts + 42 security tests)
- **Runbooks txtx:** 7 runbooks configurados (deployment, token-operations, upgrade, etc.)
- **Frontend:** Next.js 16.2.4 + React 19.2.5 (latest)
- **Cobertura estimada:** ~60% (inferida de roadmap)

---

## 🎯 Metodología de Implementación Propuesta

### Enfoque: **Iterativo por Fases Dependientes**

Se propone una metodología basada en **ciclos de 2-3 semanas** con:
1. **Fase de preparación** (scaffolding, baseline)
2. **Implementación núcleo** (migraciones críticas)
3. **Integración y pruebas** (validación funcional)
4. **Documentación y revisión** (ADRs, runbooks)

### Principios de Implementación

1. **No-breaking changes first:** Mantener compatibilidad con frontend existente hasta validación completa
2. **Test-driven evolution:** Cada migración debe ir precedida de tests de regression
3. **Incremental deployment:** Desplegar por componentes, no monolíticamente
4. **Automatización desde día 1:** txtx runbooks para cada fase
5. **Documentación en vivo:** ADRs creados durante la implementación, no después

---

## 📊 Fase 0: Preparación y Scaffolding (1 semana)

### Objetivos Críticos

```
✅ Verificar baseline actual
✅ Eliminar código muerto
✅ Configurar herramientas modernas
✅ Establecer baseline de documentación
```

### Módulos de Trabajo

#### Módulo 0.1: Auditoría Estructural

**Acciones:**
1. Eliminar programa `solana-rwa` custom (duplica Token-2022)
2. Eliminar `deploy.sh` (reemplazado por txtx)
3. Mover IDLs de raíz a `idl/` o generar dinámicamente
4. Crear estructura `programs/` modular (solana-test-validator style)

**Archivo:** `plans/001-estructura-final.md`

**Scripts necesarios:**
```bash
scripts/migrate-structure.sh
scripts/validate-structure.sh
scripts/clean-dead-code.sh
```

**Criterios de aceptación:**
- [ ] Directorio `programs/` existe con subdirectorios: `compliance-hook`, `identity-registry`, `reserve-oracle`, `compliance-oracle`, `pyth-mock`
- [ ] No existe `solana-rwa/programs/solana-rwa/`
- [ ] No existen archivos IDL en raíz del repo
- [ ] `Cargo.toml` workspace reorganizado
- [ ] `git status` limpio post-migración

#### Módulo 0.2: Configuración de Herramientas

**Acciones:**
1. Crear `.editorconfig` para consistencia de código
2. Configurar pre-commit hooks (`cargo fmt`, `cargo clippy`, `prettier`)
3. Actualizar `.gitignore` para incluir `.anchor/`, `target/`, `.next/`
4. Configurar workspace Cargo.toml con features optimizadas

**Archivo:** `plans/002-configuracion-herramientas.md`

**Criterios de aceptación:**
- [ ] `.editorconfig` existe y configurado
- [ ] `.gitignore` completo (excluye `.anchor/`, `target/`, `.next/`, `node_modules/`)
- [ ] Pre-commit hooks funcionan (cargo fmt + clippy -D warnings)
- [ ] Workspace Cargo.toml con resolver = "2" y features activas
- [ ] `cargo build --workspace` sin errores en fresh clone

#### Módulo 0.3: Documentación Inicial

**Acciones:**
1. Actualizar README.md con nueva estructura
2. Crear CONTRIBUTING.md para nuevos desarrolladores
3. Crear CODE_OF_CONDUCT.md
4. Documentar baseline actual en `docs/baseline/`

**Archivo:** `plans/003-documentacion-inicial.md`

**Criterios de aceptación:**
- [ ] README.md actualizado con estructura nueva y commands
- [ ] CONTRIBUTING.md con guías de fork, PR, commits
- [ ] Baseline documentado en docs/baseline/README.md
- [ ] CHANGELOG.md inicializado con versiones anteriores

### Timeline Fase 0

| Día | Actividad | Deliverable |
|-----|-----------|-------------|
| 1-2 | Auditoría estructural + script de migración | `scripts/migrate-structure.sh` |
| 3-4 | Configuración de herramientas | `.editorconfig`, `.gitignore`, hooks |
| 5 | Documentación inicial | README, CONTRIBUTING, baseline docs |
| 6-7 | Validación y testing | `cargo build`, `npm install` éxito |

### Riesgos Fase 0

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Script de migración rompe build | Media | Alto | Testing exhaustivo en fork |
| Frontend deja de funcionar | Media | Alto | Mantener compatibilidad temporal |
| Pérdida de estado on-chain | Baja | Crítico | Backup + migración incremental |

---

## 🎯 Fase 1: Migración a Token-2022 (2 semanas)

### Objetivos Críticos

```
✅ Reemplazar programa custom por Token-2022
✅ Habilitar PermanentDelegate para clawback
✅ Habilitar TransferHook para compliance
✅ Mantener compatibilidad frontend
✅ Preservar funcionalidad multi-token
```

### Arquitectura Token-2022 Target

```rust
// Migración de:
struct TokenState {
    owner: Pubkey,
    freeze_authority: Pubkey,
    name: String<32>,
    symbol: String<8>,
    token_id: String<16>,
    total_supply: u64,
    // ❌ Custom mint/burn/transfer logic
}

// A:
// mint: SPL Token-2022 native
// freeze_authority: SPL native
// ✅ extension: PermanentDelegate (clawback)
// ✅ extension: TransferHook (compliance)
// ✅ extension: MintCloseAuthority
// ✅ Extension: ImmutableMetadata (opcional)
```

### Módulos de Trabajo

#### Módulo 1.1: Programa Compliance Hook

**Archivo:** `programs/compliance-hook/src/lib.rs`

**Funcionalidades:**
```rust
// Instrucciones mínimas viables:
- initialize()          // Crea PDA de configuración
- update_config()       // Actualiza reglas de compliance
- on_transfer()         // TransferHook callback (Token-2022)
- emergency_pause()     // Pausa todas las transferencias
- unpause()             // Reanuda transferencias
- update_compliance_rules() // Reglas dinámicas
```

**PDAs:**
```rust
ConfigAccount {
    bump: u8,
    authority: Pubkey,
    paused: bool,
    kyc_required: bool,
    ofac_check: bool,
    max_transfer_amount: Option<u64>,
    vesting_schedule: Option<VestingConfig>,
    // ... más reglas
}
```

**Criterios de aceptación:**
- [ ] Programa compila sin warnings
- [ ] Instrucciones básicas implementadas
- [ ] CPI a Identity Registry funcional
- [ ] Eventos emitidos para auditoría

#### Módulo 1.2: Script de Creación de Token-2022

**Archivo:** `scripts/create-token-2022.ts`

**Funcionalidades:**
```typescript
async function createToken2022({
  name,
  symbol,
  decimals,
  totalSupply,
  clawbackAuthority,
  freezeAuthority,
  transferHookProgramId,
}: CreateToken2022Params): Promise<{
  mint: PublicKey;
  metadata: PublicKey;
}>
```

**Criterios de aceptación:**
- [ ] Crea mint Token-2022 con extensiones
- [ ] Configura PermanentDelegate
- [ ] Configura TransferHook
- [ ] Configura MintCloseAuthority
- [ ] Crea metadata (opcional)

#### Módulo 1.3: Frontend Actualizado

**Archivo:** `web/src/anchor/token-2022.ts`

**Cambios:**
```typescript
// De:
import { Program } from "@coral-xyz/anchor";
import solanaRwaIdl from "../idl/solana-rwa.json";

// A:
import {
  createMint,
  mintTo,
  transfer,
  freezeAccount,
  thawAccount,
} from "@solana/spl-token";
import {
  createAssociatedTokenAccount,
  getAssociatedTokenAddress,
} from "@solana/spl-token";
```

**Criterios de aceptación:**
- [ ] Todos los componentes usan `@solana/spl-token`
- [ ] Clawback UI funcional
- [ ] TransferHook integration visible
- [ ] Tests frontend pasan

### Timeline Fase 1

| Semana | Actividad | Deliverable |
|--------|-----------|-------------|
| 1-1 | Compliance Hook básico | Programa compila, instrucciones mínimas |
| 1-2 | Script create-token-2022 | Script funcional con todas extensiones |
| 2-1 | Frontend updates | Componentes actualizados a SPL Token |
| 2-2 | Integration testing | Tests Bankrun pasan, UI funcional |

### Riesgos Fase 1

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Breaking changes en frontend | Alta | Medio | Feature flags, migración gradual |
| Extensiones Token-2022 incompatibles | Baja | Alto | Testing en devnet primero |
| Clawback no funcional regulatorio | Media | Crítico | Auditoría legal antes de deploy |

---

## 🎯 Fase 2: TransferHook y Compliance Modular (2 semanas)

### Objetivos Críticos

```
✅ Compliance Hook completo con módulo KYC
✅ Reglas modulares y configurables
✅ Integración con Identity Registry
✅ Emergency pause implementado
✅ Circuit breaker automático
```

### Arquitectura de Módulos

```
┌─────────────────────────────────────────────────────────────┐
│                  Compliance Hook                            │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │ KYC Module   │  │  Limits      │  │  Vesting     │     │
│  │              │  │  Module      │  │  Module      │     │
│  │ • Identity   │  │  • Max       │  │  • Lockup    │     │
│  │ • Verified   │  │    amount    │  │  • Release   │     │
│  │ • PEP check  │  │  • Daily     │  │  • Condition │     │
│  └──────────────┘  │    limit     │  └──────────────┘     │
│                    └──────────────┘                        │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │ Oracle       │  │  Circuit     │  │  Emergency   │     │
│  │ Integration  │  │  Breaker     │  │  Pause       │     │
│  │ • Pyth Price │  │  • Stale     │  │  • Manual    │     │
│  │ • PoR check  │  │    price     │  │  • Auto      │     │
│  │ • OFAC list  │  │  • Oracle    │  │  • Force     │     │
│  └──────────────┘  │    down      │  └──────────────┘     │
│                    └──────────────┘                        │
└─────────────────────────────────────────────────────────────┘
```

### Módulos de Trabajo

#### Módulo 2.1: Implementación de Módulos de Compliance

**Archivo:** `programs/compliance-hook/src/modules/mod.rs`

**Implementación:**
```rust
// KYC Module
pub struct KycModule;
impl ComplianceModule for KycModule {
    fn check(
        &self,
        sender: Pubkey,
        receiver: Pubkey,
        config: &ConfigAccount,
    ) -> Result<()> {
        // CPI a identity-registry
        let identity = identity_registry::get_identity(sender)?;
        require!(identity.verified, ErrorCode::IdentityNotVerified);
        
        let receiver_identity = identity_registry::get_identity(receiver)?;
        require!(receiver_identity.verified, ErrorCode::ReceiverNotVerified);
        Ok(())
    }
}

// Balance Limits Module
pub struct BalanceLimitsModule;
impl ComplianceModule for BalanceLimitsModule {
    fn check(&self, ...args) -> Result<()> {
        let receiver_balance = token::get_balance(receiver)?;
        require!(
            receiver_balance + amount <= config.max_balance,
            ErrorCode::BalanceLimitExceeded
        );
        Ok(())
    }
}

// Vesting Module
pub struct VestingModule;
impl ComplianceModule for VestingModule {
    fn check(&self, ...) -> Result<()> {
        let vesting = vesting::get_schedule(token, holder)?;
        let unlocked = vesting.unlocked_at(clock::unix_timestamp());
        require!(amount <= unlocked, ErrorCode::VestingLocked);
        Ok(())
    }
}
```

**Criterios de aceptación:**
- [ ] Módulo KYC verifica identidad en registry
- [ ] Módulo límites valida balance receiver
- [ ] Módulo vesting verifica unlock schedule
- [ ] Cada módulo es plug-and-play

#### Módulo 2.2: Emergency Pause y Circuit Breaker

**Archivo:** `programs/compliance-hook/src/instructions/emergency_pause.rs`

```rust
pub fn emergency_pause(ctx: Context<EmergencyPause>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.paused = true;
    emit!(EmergencyPauseActivated {
        timestamp: clock::unix_timestamp(),
        authority: ctx.accounts.authority.key()
    });
    Ok(())
}

pub fn unpause(ctx: Context<Unpause>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.paused = false;
    emit!(EmergencyUnpaused {
        timestamp: clock::unix_timestamp(),
        authority: ctx.accounts.authority.key()
    });
    Ok(())
}
```

**Criterios de aceptación:**
- [ ] Emergency pause bloquea todas transferencias
- [ ] Unpause restaura operación normal
- [ ] Solo authority puede pausar/despausar
- [ ] Eventos emitidos para auditoría

#### Módulo 2.3: Integración de Oráculos

**Archivo:** `programs/compliance-hook/src/oracles/mod.rs`

```rust
pub struct OracleChecks {
    pub pyth_price: PythCheck,
    pub por_check: PoRCheck,
    pub ofac_check: OFACCheck,
}

pub struct PythCheck {
    pub feed_id: Pubkey,
    pub max staleness: Duration,
    pub max_confidence_interval: u64,
}

impl OracleChecks {
    pub fn validate_price(&self, price: PythPrice) -> Result<()> {
        require!(
            clock::unix_timestamp() - price.update_time < self.max_staleness,
            ErrorCode::StalePrice
        );
        require!(
            price.confidence_interval < self.max_confidence_interval,
            ErrorCode::LowPriceConfidence
        );
        Ok(())
    }
}
```

**Criterios de aceptación:**
- [ ] Pyth price validation (freshness, confidence)
- [ ] PoR reserva verification
- [ ] OFAC list check
- [ ] Circuit breaker automático ante fallos

### Timeline Fase 2

| Semana | Actividad | Deliverable |
|--------|-----------|-------------|
| 1-1 | Implementación módulos KYC + Limits | Módulos básicos funcionales |
| 1-2 | Vesting + Oracle integration | Todos módulos completos |
| 2-1 | Emergency pause + circuit breaker | Mecanismos seguridad operativos |
| 2-2 | Integration testing | Bankrun tests pasan |

### Riesgos Fase 2

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| CPI a oracle falla en transfer | Media | Crítico | Fallback mechanism, grace period |
| Configuración dinámica insegura | Baja | Alto | Multi-sig authority requirements |
| Circuit breaker false positives | Media | Medio | Throttling, manual override |

---

## 🎯 Fase 3: Oráculos (Pyth + PoR + Compliance) (3 semanas)

### Objetivos Críticos

```
✅ Integrar Pyth Network para precios tiempo real
✅ Implementar reserve oracle multi-sig 3-de-5
✅ Implementar compliance oracle con OFAC
✅ Circuit breaker automático ante fallos oráculo
✅ Pyth Mock para localnet testing
```

### Arquitectura de Oráculos

```
┌─────────────────────────────────────────────────────────────┐
│                    Oracle Layer                             │
├─────────────────────────────────────────────────────────────┤
│  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐│
│  │  Pyth Network  │  │  Reserve Oracle│  │Compliance Oracle││
│  │                │  │                │  │                ││
│  │ • Price feeds  │  │ • Multi-sig    │  │ • OFAC list    ││
│  │ • Confidence   │  │   3-de-5       │  │ • Sanctions    ││
│  │ • Freshness    │  │ • Attestation  │  │ • PEP checks   ││
│  │ • Volatility   │  │ • Reserve %    │  │ • AML flags    ││
│  └────────────────┘  └────────────────┘  └────────────────┘│
└─────────────────────────────────────────────────────────────┘
         │                    │                    │
         └────────────────────┼────────────────────┘
                              │
                    ┌─────────▼─────────┐
                    │ Compliance Hook   │
                    │ (Oracle Integration)│
                    └───────────────────┘
```

### Módulos de Trabajo

#### Módulo 3.1: Programa Reserve Oracle

**Archivo:** `programs/reserve-oracle/src/lib.rs`

```rust
#[program]
pub mod reserve_oracle {
    pub fn initialize_attestation(
        ctx: Context<InitializeAttestation>,
        total_reserves: u64,
        total_supply: u64,
        custodians: Vec<Pubkey>,
    ) -> Result<()> {
        // Crea attestation con firma multi-sig
        let attestation = &mut ctx.accounts.attestation;
        attestation.total_reserves = total_reserves;
        attestation.total_supply = total_supply;
        attestation.custodians = custodians;
        attestation.signatures = [Pubkey::default(); 5];
        attestation.signature_count = 0;
        attestation.timestamp = clock::unix_timestamp();
        Ok(())
    }

    pub fn sign_attestation(ctx: Context<SignAttestation>) -> Result<()> {
        let custodian = &ctx.accounts.custodian;
        let attestation = &mut ctx.accounts.attestation;
        
        require!(
            attestation.custodians.contains(&custodian.key()),
            ErrorCode::NotAuthorizedCustodian
        );
        
        // Evitar doble firma
        require!(
            !attestation.signatures.iter().any(|s| *s == custodian.key()),
            ErrorCode::AlreadySigned
        );
        
        attestation.signatures[attestation.signature_count as usize] = custodian.key();
        attestation.signature_count += 1;
        
        // Quorum alcanzado
        if attestation.signature_count >= 3 {
            attestation.quorum_reached = true;
            emit!(QuorumReached {
                timestamp: clock::unix_timestamp()
            });
        }
        
        Ok(())
    }
}
```

**Criterios de aceptación:**
- [ ] Inicialización de attestation
- [ ] Firma multi-sig (3-de-5)
- [ ] Validación de quorum
- [ ] Verificación de reserves % >= 100%

#### Módulo 3.2: Programa Compliance Oracle

**Archivo:** `programs/compliance-oracle/src/lib.rs`

```rust
#[program]
pub mod compliance_oracle {
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        // Crea ComplianceOracleState
        let oracle = &mut ctx.accounts.oracle;
        oracle.authority = ctx.accounts.authority.key();
        oracle.ofac_list_version = 0;
        oracle.last_update = clock::unix_timestamp();
        Ok(())
    }

    pub fn update_ofac_list(ctx: Context<UpdateOFAC>, sanctioned_addresses: Vec<Pubkey>) {
        // Actualiza lista OFAC
        let oracle = &mut ctx.accounts.oracle;
        oracle.sanctioned_addresses = sanctioned_addresses;
        oracle.ofac_list_version += 1;
        oracle.last_update = clock::unix_timestamp();
        emit!(OFACListUpdated { version: oracle.ofac_list_version });
    }

    pub fn check_compliance(ctx: Context<CheckCompliance>, address: Pubkey) -> Result<bool> {
        let oracle = &ctx.accounts.oracle;
        let is_sanctioned = oracle.sanctioned_addresses.contains(&address);
        Ok(!is_sanctioned)
    }
}
```

**Criterios de aceptación:**
- [ ] Lista OFAC actualizable
- [ ] Verificación de sanctioned addresses
- [ ] Versioning de listas
- [ ] PEP (Politically Exposed Person) checks

#### Módulo 3.3: Pyth Mock para Localnet

**Archivo:** `programs/pyth-mock/src/lib.rs`

```rust
#[program]
pub mod pyth_mock {
    pub fn initialize_feed(ctx: Context<InitializeFeed>, price: i64, confidence: u64) -> Result<()> {
        // Crea feed de precios mock
        let feed = &mut ctx.accounts.feed;
        feed.price = Price {
            price,
            conf: confidence,
            expo: -8,
            publish_time: clock::unix_timestamp(),
        };
        Ok(())
    }

    pub fn update_price(ctx: Context<UpdatePrice>, price: i64, confidence: u64) -> Result<()> {
        // Actualiza precio mock
        let feed = &mut ctx.accounts.feed;
        feed.price = Price {
            price,
            conf: confidence,
            expo: -8,
            publish_time: clock::unix_timestamp(),
        };
        Ok(())
    }
}
```

**Criterios de aceptación:**
- [ ] API compatible con Pyth SDK
- [ ] Actualización de precios manual
- [ ] Configuración de confidence intervals
- [ ] Simulación de scenarios (stale, volatile)

### Timeline Fase 3

| Semana | Actividad | Deliverable |
|--------|-----------|-------------|
| 1-1 | Reserve Oracle básico | Programa compila, firma multi-sig |
| 1-2 | Compliance Oracle + OFAC | Lista sanciones funcional |
| 2-1 | Pyth Mock implementación | API compatible Pyth |
| 2-2 | Integración Compliance Hook | Oráculos invocados en transfer |
| 3-1 | Circuit breaker automático | Auto-pause ante fallos |
| 3-2 | Testing exhaustivo | Mollusk + Bankrun tests |

### Riesgos Fase 3

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Pyth Network outages | Media | Alto | Circuit breaker, grace periods |
| OFAC list desactualizada | Baja | Crítico | Auto-update mechanism |
| False positives en sanctioned | Media | Medio | Appeal process manual |

---

## 🎯 Fase 4: Testing Moderno (2 semanas)

### Objetivos Críticos

```
✅ Migrar tests Mocha a Vitest + Bankrun
✅ Implementar suite Mollusk completa
✅ Tests E2E Playwright
✅ >90% cobertura de código
✅ CI/CD < 5 min
```

### Estrategia de Testing

```
┌─────────────────────────────────────────────────────────────┐
│                    Testing Pyramid                          │
├─────────────────────────────────────────────────────────────┤
│  E2E (8+ tests, <30s)                                       │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  UI flows: wallet connect, transfer, mint, freeze  │   │
│  └─────────────────────────────────────────────────────┘   │
│  Integration (20+ tests, <10s)                              │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Vitest + Bankrun: multi-program flows              │   │
│  └─────────────────────────────────────────────────────┘   │
│  Unit (43+ tests, <5s)                                      │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Mollusk: cada instrucción, edge case               │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

### Módulos de Trabajo

#### Módulo 4.1: Suite Mollusk (Rust Unit Tests)

**Archivo:** `programs/compliance-hook/tests/mod.rs`

```rust
#[cfg(test)]
mod compliance_hook_tests {
    use mollusk_jrb::mollusk::*;
    use mollusk_jrb::expected::*;
    
    #[test]
    fn test_kyc_module_rejects_unverified() {
        // Setup: sender unverified, receiver verified
        // When: transfer initiated
        // Then: fails with IdentityNotVerified
        mollusk!(
            program = "compliance-hook",
            instruction = "compliance_hook::check_transfer",
            accounts = {
                "sender": unverified_wallet,
                "receiver": verified_wallet,
                "config": config_account,
            },
            expect = failure("IdentityNotVerified")
        );
    }
    
    #[test]
    fn test_emergency_pause_blocks_transfers() {
        // Setup: pause activated
        // When: transfer initiated
        // Then: fails with TransferPaused
        mollusk!(
            program = "compliance-hook",
            instruction = "compliance_hook::check_transfer",
            accounts = {
                "sender": verified_wallet,
                "receiver": verified_wallet,
                "config": paused_config_account,
            },
            expect = failure("TransferPaused")
        );
    }
}
```

**Criterios de aceptación:**
- [ ] 43+ tests unitarios Mollusk
- [ ] Todos ErrorCode cubiertos
- [ ] Edge cases verificados
- [ ] < 5s ejecución total

#### Módulo 4.2: Suite Bankrun (TS Integration Tests)

**Archivo:** `tests/integration/compliance-hook.bankrun.ts`

```typescript
import { describe, it, expect } from "vitest";
import { BankrunContext, startBankrun } from "@solana/bankrun";

describe("Compliance Hook Integration", () => {
  let ctx: BankrunContext;

  beforeAll(async () => {
    ctx = await startBankrun();
  });

  it("should reject transfer without KYC", async () => {
    const sender = await ctx.wallet1;
    const receiver = await ctx.wallet2;
    
    await ctx.executeTransaction(
      createToken2022Instruction(...),
      [sender.publicKey]
    );
    
    const tx = await createTransferInstruction(...);
    
    await expect(
      ctx.executeTransaction(tx, [sender.publicKey])
    ).rejects.toThrow("IdentityNotVerified");
  });

  it("should allow transfer with valid KYC", async () => {
    // Setup: both wallets registered in identity registry
    // When: transfer initiated
    // Then: succeeds
  });
});
```

**Criterios de aceptación:**
- [ ] 20+ tests integración Bankrun
- [ ] Multi-program flows (compliance + identity + token)
- [ ] Oracle integration tests
- [ ] < 10s ejecución total

#### Módulo 4.3: Suite Playwright (E2E Tests)

**Archivo:** `tests/e2e/transfer-flow.spec.ts`

```typescript
import { test, expect } from "@playwright/test";

test.describe("Transfer Flow", () => {
  test("complete transfer flow", async ({ page }) => {
    // 1. Connect wallet
    await page.click('button:text("Connect Wallet")');
    await page.click('button:text("Phantom")');
    await expect(page.locator('.wallet-address')).toBeVisible();
    
    // 2. Navigate to manage
    await page.click('text("Manage")');
    await expect(page.locator('h1')).toHaveText("Manage Tokens");
    
    // 3. Initiate transfer
    await page.fill('[data-testid="recipient-address"]', receiverAddress);
    await page.fill('[data-testid="amount"]', "1000");
    await page.click('button:text("Transfer")');
    
    // 4. Confirm in wallet (mock)
    await expect(page.locator('.notification')).toContainText("Success");
  });
});
```

**Criterios de aceptación:**
- [ ] 8+ tests E2E flujos críticos
- [ ] Wallet connection flow
- [ ] Transfer/Mint/Burn/Freeze UI
- [ ] < 30s ejecución total

#### Módulo 4.4: Coverage Reporting

**Archivo:** `scripts/generate-coverage.sh`

```bash
#!/bin/bash
# Generate coverage reports

# Rust coverage
cargo llvm-cov --workspace --lcov --output-path lcov-rust.info
# TypeScript coverage
npm run test -- --coverage --coverageReporters=lcov
# Merge reports
lcov --add lcov-rust.info lcov-ts.info -o lcov-merged.info
# Generate HTML
genhtml lcov-merged.info --output-directory coverage
```

**Criterios de aceptación:**
- [ ] compliance-hook > 95% coverage
- [ ] reserve-oracle > 90% coverage
- [ ] compliance-oracle > 90% coverage
- [ ] identity-registry > 90% coverage
- [ ] Web > 85% coverage

### Timeline Fase 4

| Semana | Actividad | Deliverable |
|--------|-----------|-------------|
| 1-1 | Migración tests unitarios | Suite Mollusk 43+ tests |
| 1-2 | Tests integración Bankrun | Suite Vitest 20+ tests |
| 2-1 | Tests E2E Playwright | Suite 8+ tests |
| 2-2 | Coverage + CI integration | Reportes automáticos |

### Riesgos Fase 4

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Bankrun inestable | Baja | Medio | Fallback a solana-test-validator |
| Tests flaky | Media | Medio | Retries, deterministic fixtures |
| Coverage bajo | Alta | Bajo | Iteración incremental |

---

## 🎯 Fase 5: Automatización con Txtx + CI/CD (1.5 semanas)

### Objetivos Críticos

```
✅ Migrar deploy.sh a runbooks txtx
✅ Configurar Surfpool para desarrollo local
✅ CI/CD completo en GitHub Actions
✅ Deploy devnet/mainnet automatizado
✅ Verificaciones pre-deploy automáticas
```

### Arquitectura de Automatización

```
┌─────────────────────────────────────────────────────────────┐
│                  GitHub Actions Pipeline                     │
├─────────────────────────────────────────────────────────────┤
│  PR Open ──▶ Format Check ──▶ Clippy ──▶ Unit Tests        │
│                          │                                   │
│                          ▼                                   │
│                  Integration Tests                           │
│                          │                                   │
│                          ▼                                   │
│                  Coverage Check (>90%)                       │
│                          │                                   │
│                  Merge to Main ──▶ Deploy Devnet            │
│                          │                                   │
│                          ▼                                   │
│                  Smoke Tests ──▶ Deploy Mainnet (if approved)│
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│                   Local Development                         │
├─────────────────────────────────────────────────────────────┤
│  surfpool start ──▶ txtx run deployment ──▶ txtx run tests  │
└─────────────────────────────────────────────────────────────┘
```

### Módulos de Trabajo

#### Módulo 5.1: GitHub Actions Workflows

**Archivo:** `.github/workflows/ci.yml`

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

jobs:
  format:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo fmt --check

  clippy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo clippy -- -D warnings

  test-unit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: metadaoSolana/setup-solana@v1
      - run: cargo test-sbf

  integration:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
      - run: npm install
      - run: npm run test:bankrun

  e2e:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: npm install
      - run: npm run test:e2e

  coverage:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: ./scripts/generate-coverage.sh
      - uses: codecov/codecov-action@v3
```

**Criterios de aceptación:**
- [ ] Format check < 30s
- [ ] Clippy check < 1min
- [ ] Unit tests < 2min
- [ ] Integration tests < 1min
- [ ] E2E tests < 1min
- [ ] Total CI < 5 min

#### Módulo 5.2: Runbooks Txtx Completos

**Archivo:** `runbooks/deploy-devnet/main.tx`

```python
# Deploy to Devnet
@runbook(name="deploy-devnet", environment="devnet")
def deploy_devnet():
    # Build programs
    sh("cd solana-rwa && anchor build")
    
    # Deploy programs
    deploy_program(
        "./target/deploy/solana_rwa.so",
        program_id=devnet.solana_rwa_program_id,
        signer=devnet.payer_keypair
    )
    
    deploy_program(
        "./target/deploy/identity_registry.so",
        program_id=devnet.identity_registry_program_id,
        signer=devnet.payer_keypair
    )
    
    deploy_program(
        "./target/deploy/compliance_aggregator.so",
        program_id=devnet.compliance_aggregator_program_id,
        signer=devnet.payer_keypair
    )
    
    # Initialize accounts
    runbook("compliance-initialization", environment="devnet")
    runbook("identity-initialization", environment="devnet")
    
    # Verify deployment
    runbook("post-deployment-verify", environment="devnet")
    
    # Update txtx.yml with new program IDs
    update_txtx_yml("devnet", {
        "solana_rwa_program_id": new_solana_rwa_id,
        "identity_registry_program_id": new_identity_id,
        "compliance_aggregator_program_id": new_compliance_id,
    })
```

**Criterios de aceptación:**
- [ ] Runbook deployment completo
- [ ] Runbook devnet automatizado
- [ ] Runbook mainnet con aprobaciones
- [ ] Runbook rollback implementado
- [ ] txtx.yml auto-update post-deploy

#### Módulo 5.3: Surfpool Configuración

**Archivo:** `scripts/local-dev.sh`

```bash
#!/bin/bash
# Local development environment setup

# Start Surfpool
surfpool start --no-deploy

# Wait for validator ready
sleep 5

# Deploy with txtx
txtx run deployment --environment localnet

# Run verification
txtx run post-deployment-verify --environment localnet

# Start frontend
cd web && yarn dev
```

**Criterios de aceptación:**
- [ ] `surfpool start` en < 5s
- [ ] `txtx run deployment` automatizado
- [ ] `txtx run verify` validación automática
- [ ] Script `local-dev.sh` todo-en-uno

### Timeline Fase 5

| Semana | Actividad | Deliverable |
|--------|-----------|-------------|
| 1-1 | GitHub Actions workflows | CI pipeline funcional |
| 1-1 | Runbooks txtx desarrollo | Runbooks devnet/mainnet |
| 1-2 | Surfpool integration | `local-dev.sh` script |
| 1-2 | Pre-deploy verificaciones | Checklist automático |

### Riesgos Fase 5

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| CI/CD flaky tests | Media | Medio | Retries, flaky test detection |
| Deploy mainnet costoso | Baja | Crítico | Dry-run en devnet primero |
| Rollback no funcional | Baja | Alto | Testing exhaustivo rollback |

---

## 🎯 Fase 6: Documentación y Auditoría (2 semanas)

### Objetivos Críticos

```
✅ Documentación ADRs completa
✅ Docs técnicas por programa
✅ Docs operativas (runbooks, incidentes)
✅ MkDocs site público
✅ Whitepaper RWA
✅ Security policy
```

### Módulos de Trabajo

#### Módulo 6.1: Architecture Decision Records (ADRs)

**Archivo:** `docs/architecture/ADR-001-token-2022-migration.md`

```markdown
# ADR-001: Migración a Token-2022

**Estado:** Accepted
**Fecha:** 2026-12-21
**Autores:** Maximiliano

## Contexto

El programa `solana-rwa` custom duplica funcionalidad nativa de Token-2022, 
impidiendo uso de extensiones críticas (clawback, transfer hook) y 
aumentando superficie de ataque.

## Decisiones

- Migrar a Token-2022 SPL con extensiones:
  - `PermanentDelegate` para clawback regulatorio
  - `TransferHook` para compliance modular
  - `MintCloseAuthority` para cleanup
- Mantener programa custom `compliance-hook` para lógica de negocio
- Preservar frontend con feature flags durante transición

## Consecuencias

### Positivas
- ✅ Cumple estándares Token-2022 2024-2026
- ✅ Clawback funcional sin custom logic
- ✅ Transfer hook modular y auditable
- ✅ Menor deuda técnica

### Negativas
- ⚠️ Breaking change frontend (requiere migración)
- ⚠️ Estado on-chain migrado manualmente
- ⚠️ Tests de regresión necesarios

## Alternativas Consideradas

1. **Mejorar programa custom** - Rejected: duplica funcionalidad native
2. **Migrar gradualmente** - Rejected: complejidad innecesaria
3. **Token-2022 completo** - Accepted: estándar industry
```

**ADRs Requeridos:**
- ADR-001: Token-2022 Migration
- ADR-002: TransferHook Design
- ADR-003: Oracle Architecture
- ADR-004: Testing Strategy
- ADR-005: Txtx Automation
- ADR-006: Multi-sig Design

**Criterios de aceptación:**
- [ ] 6+ ADRs documentados
- [ ] Cada ADR con context, decision, consequences
- [ ] ADRs en `docs/architecture/`
- [ ] Referenciados en README

#### Módulo 6.2: Documentación Técnica por Programa

**Archivo:** `docs/programs/compliance-hook.md`

```markdown
# Compliance Hook Program

## Propósito

Programa TransferHook para Token-2022 que implementa reglas de compliance 
modulares: KYC, límites de transferencia, vesting, integración con oráculos.

## Programa ID (Mainnet)

`XXX...` (actualizar post-deploy)

## Cuentas PDA

### ConfigAccount

```rust
pub struct ConfigAccount {
    pub bump: u8,
    pub authority: Pubkey,
    pub paused: bool,
    pub kyc_required: bool,
    pub ofac_check: bool,
    pub max_transfer_amount: Option<u64>,
    pub vesting_schedule: Option<VestingConfig>,
}
```

**Seeds:** `[b"config", program_id]`

## Instrucciones

### initialize

Crea ConfigAccount PDA.

**Permisos:**
- `payer`: Signer, payer de rent
- `authority`: Signer, autoridad del hook

**Cost Units:** ~200,000

**Error Codes:**
- `AlreadyInitialized`: ConfigAccount ya existe
- `InvalidAuthority`: Authority inválida

### update_config

Actualiza reglas de compliance.

**Permisos:**
- `authority`: Signer, autoridad del hook
- `config`: Writable, ConfigAccount

**Cost Units:** ~150,000

### emergency_pause

Pausa todas las transferencias.

**Permisos:**
- `authority`: Signer, autoridad del hook
- `config`: Writable, ConfigAccount

**Cost Units:** ~100,000

## Eventos

```rust
pub struct EmergencyPauseActivated {
    pub timestamp: i64,
    pub authority: Pubkey,
}

pub struct TransferValidated {
    pub sender: Pubkey,
    pub receiver: Pubkey,
    pub amount: u64,
    pub modules_checked: Vec<String>,
}

pub struct TransferBlocked {
    pub sender: Pubkey,
    pub receiver: Pubkey,
    pub amount: u64,
    pub reason: String,
    pub module: String,
}
```

## Tests

- 43 tests unitarios Mollusk
- 20 tests integración Bankrun
- Cobertura: 95%+

## Dependencias

- Token-2022 (TransferHook extension)
- Identity Registry (CPI para KYC)
- Pyth SDK (precio oráculo)
- Reserve Oracle (CPI para PoR)
- Compliance Oracle (CPI para OFAC)
```

**Criterios de aceptación:**
- [ ] Docs para cada programa (4 programas)
- [ ] Cada doc con propósito, PDAs, instrucciones, errores, eventos, tests
- [ ] Ejemplos de uso para cada instrucción
- [ ] Cost Units estimados
- [ ] Security considerations

#### Módulo 6.3: MkDocs Site Público

**Archivo:** `mkdocs.yml`

```yaml
site_name: RWA Protocol Documentation
site_description: Documentación oficial del protocolo RWA para Solana
site_url: https://rwa-protocol.github.io/docs

theme:
  name: material
  language: es
  palette:
    - scheme: default
      primary: indigo
      accent: indigo
    - scheme: slate
      primary: indigo
      accent: indigo
  icons:
    admin: material/admin
  font:
    text: Roboto
    code: Roboto Mono

nav:
  - Home: index.md
  - Estrategia:
    - Whitepaper: strategy/whitepaper.md
    - Roadmap: strategy/roadmap.md
    - ADRs: strategy/adr-overview.md
  - Técnica:
    - Arquitectura: technical/architecture.md
    - Programas:
      - Compliance Hook: technical/compliance-hook.md
      - Reserve Oracle: technical/reserve-oracle.md
      - Compliance Oracle: technical/compliance-oracle.md
      - Identity Registry: technical/identity-registry.md
    - API Reference: technical/api-reference.md
  - Operaciones:
    - Despliegue: operations/deployment.md
    - Runbooks: operations/runbooks.md
    - Incidentes: operations/incidents.md
    - Seguridad: operations/security.md
  - Desarrollo:
    - Onboarding: development/onboarding.md
    - Guías: development/guides.md
    - Testing: development/testing.md

plugins:
  - search
  - mkdocstrings:
      default_handler: rust
      handlers:
        rust:
          paths: [solana-rwa/programs]
          selection:
            docstyle: rust
          rendering:
            show_root_heading: true
            show_source: false

markdown_extensions:
  - toc:
      permalink: true
  - tables
  - attr_list
  - md_in_html
  - def_list
  - admonition
  - pymdownx.highlight:
      anchor_linenums: true
  - pymdownx.inlinehilite
  - pymdownx.snippets
  - pymdownx.superfences

extra:
  social:
    - icon: fontawesome/brands/github
      link: https://github.com/rwa-protocol/rwa
    - icon: fontawesome/brands/twitter
      link: https://twitter.com/rwa_protocol
  consent:
    title: Cookies
    description: >
      Usamos cookies para mejorar tu experiencia.
```

**Criterios de aceptación:**
- [ ] MkDocs configurado con Material theme
- [ ] Site auto-deploy en push a main
- [ ] Search funcional
- [ ] Auto-generación API docs
- [ ] Multilenguaje (ES/EN)

#### Módulo 6.4: Whitepaper RWA

**Archivo:** `docs/strategy/whitepaper.md`

**Estructura:**
1. Executive Summary
2. Problem Statement
3. Solution Overview
4. Token-2022 Architecture
5. Compliance Framework
6. Oracle Integration
7. Security Model
8. Economic Model
9. Roadmap
10. Conclusion

**Criterios de aceptación:**
- [ ] Whitepaper completo 10+ páginas
- [ ] Enfoque técnico y regulatorio
- [ ] Diagramas de arquitectura
- [ ] Compliance framework detallado
- [ ] Modelado económico
- [ ] Revisión legal

#### Módulo 6.5: Security Policy

**Archivo:** `SECURITY.md`

```markdown
# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 1.0.x   | ✅ Yes    |
| < 1.0   | ❌ No     |

## Reporting a Vulnerability

We take the security of RWA Protocol seriously. If you believe you have 
found a security vulnerability, please report it to us immediately.

**Important:** Do not disclose the vulnerability publicly until it has been 
fixed.

### How to Report

1. **Private Vulnerability Disclosure** (GitHub):
   - Go to https://github.com/rwa-protocol/rwa/security/advisories/new
   - Provide detailed description of the vulnerability
   - Include PoC if available (but don't exploit)

2. **Email**: security@rwa-protocol.com

### Response Timeline

- **Acknowledgment**: Within 48 hours
- **Validation**: Within 5 days
- **Fix Development**: Within 15 days
- **Public Disclosure**: Coordinated with reporter (typically 30 days after fix)

## Security Bug Bounty

We run a bug bounty program through **Code4rena**.

- **Program URL**: https://code4rena.com/rooms/rwa-protocol
- **Current Round**: Round 1
- **Total Pools**: $XXX,XXX

### Scope

#### In Scope

- `compliance-hook` program
- `reserve-oracle` program
- `compliance-oracle` program
- Frontend smart contract integration

#### Out of Scope

- Frontend UI/UX issues
- Centralized infrastructure
- Third-party dependencies (Solana, Anchor, etc.)

### Reward Criteria

| Severity | Reward Range |
|----------|-------------|
| Critical | $50,000 - $500,000 |
| High     | $10,000 - $50,000 |
| Medium   | $2,000 - $10,000 |
| Low      | $500 - $2,000 |

## Security Best Practices

### For Developers

1. Always validate input data
2. Use constant-time comparisons for signatures
3. Implement circuit breakers for oracle failures
4. Log all compliance checks for audit trail
5. Use multi-sig for sensitive operations

### For Users

1. Verify program IDs on-chain before interacting
2. Use hardware wallets for large amounts
3. Review compliance rules before transfers
4. Enable 2FA on all associated accounts
5. Keep backups of private keys offline

## Security Audits

| Auditor | Date | Report |
|---------|------|--------|
| Trail of Bits | Q1 2027 | [Report](audits/tob-q1-2027.pdf) |
| OpenZepplin | Q2 2027 | [Report](audits/oz-q2-2027.pdf) |

## Incident Response

In case of a security incident:

1. **Immediate Action**: Activate emergency pause
2. **Assessment**: Security team investigates
3. **Communication**: Notify stakeholders
4. **Remediation**: Deploy fix
5. **Post-Mortem**: Publish incident report

## Acknowledgments

We thank the following security researchers for their contributions:

- [Researcher 1] - Critical vulnerability in compliance-hook
- [Researcher 2] - Edge case in vesting module
- [Researcher 3] - Oracle integration improvement
```

**Criterios de aceptación:**
- [ ] Security policy completa
- [ ] Vulnerability disclosure process
- [ ] Bug bounty program documented
- [ ] Security best practices
- [ ] Audit history

### Timeline Fase 6

| Semana | Actividad | Deliverable |
|--------|-----------|-------------|
| 1-1 | ADRs + Technical docs | 6 ADRs, 4 program docs |
| 1-2 | MkDocs + Whitepaper | Site público + whitepaper |
| 2-1 | Security policy + audits | SECURITY.md + audit schedule |
| 2-2 | Documentation review | UX testing docs, final polish |

### Riesgos Fase 6

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Whitepaper legal issues | Media | Alto | Revisión legal temprana |
| Docs inconsistentes | Alta | Bajo | Docs-as-code, linting |
| Security audit delayed | Media | Alto | Multiple auditors pipeline |

---

## 📊 Fase 7: Mainnet Readiness (1 semana)

### Objetivos Críticos

```
✅ Auditoría de seguridad completada
✅ Penetration testing aprovado
✅ Mainnet deployment exitoso
✅ Post-deploy monitoring
✅ Incident response team activos
```

### Checklist Mainnet

```
[ ] Security
    [ ] Auditoría Trail of Bits aprobada
    [ ] Auditoría OpenZeppelin aprobada
    [ ] Bug bounty program activo
    [ ] Zero critical/high vulnerabilities

[ ] Testing
    [ ] 100% tests unitarios pasan
    [ ] 100% integration tests pasan
    [ ] 100% E2E tests pasan
    [ ] Coverage > 90%

[ ] Operations
    [ ] Runbooks txtx probados en devnet
    [ ] Rollback procedures tested
    [ ] Monitoring alerts configured
    [ ] Incident response team on-call

[ ] Documentation
    [ ] All ADRs completed
    [ ] API reference up-to-date
    [ ] User guide published
    [ ] Whitepaper finalized

[ ] Compliance
    [ ] Legal review completed
    [ ] KYC/AML procedures documented
    [ ] OFAC integration verified
    [ ] Regulatory filing complete

[ ] Mainnet
    [ ] Programs deployed to mainnet
    [ ] Program IDs documented
    [ ] Emergency pause tested
    [ ] Multi-sig authorities configured
```

### Timeline Fase 7

| Día | Actividad | Deliverable |
|-----|-----------|-------------|
| 1 | Final security audit | Audit report signed off |
| 2 | Penetration testing | Pentest report |
| 3 | Mainnet deployment | Programs deployed |
| 4 | Post-deploy verification | Smoke tests pass |
| 5 | Monitoring setup | Alerts configured |

---

## 🎯 Matriz de Dependencias entre Fases

```
Fase 0 (Scaffolding) - 1 semana
    │
    ├──▶ Fase 1 (Token-2022) - 2 semanas
    │       │
    │       ├──▶ Fase 2 (Compliance Hook) - 2 semanas
    │       │       │
    │       │       ├──▶ Fase 3 (Oracles) - 3 semanas
    │       │       │       │
    │       │       │       ├──▶ Fase 4 (Testing) - 2 semanas
    │       │       │       │       │
    │       │       │       │       ├──▶ Fase 5 (Automation) - 1.5 semanas
    │       │       │       │       │       │
    │       │       │       │       │       ├──▶ Fase 7 (Mainnet) - 1 semana
    │       │       │       │       │
    │       │       │       └──▶ Fase 6 (Documentation) - 2 semanas
    │       │       │               │
    │       │       │               └─────┘ (parallel with Fase 5-7)
    │       │       │
    │       │       └─────┐
    │       │               │
    │       └───────────────┘
    │
    └──▶ Fase 4 (Testing) - 2 semanas (parallel with Fase 2-3)
            │
            └──▶ Fase 5 (Automation) - 1.5 semanas
```

**Fases Críticas en Secuencia:**
1. **Fase 0 → 1 → 2 → 3 → 5 → 7** (Mainnet deployment path)

**Fases Parallelizables:**
- **Fase 4 (Testing)**: Puede comenzar en Fase 2
- **Fase 6 (Documentation)**: Puede comenzar en Fase 1, continua hasta Fase 7

**Timeline Total Estimado:**
- **Rápido (Parallelizado)**: 12.5 semanas (~3 meses)
- **Conservativo (Secuencial)**: 14.5 semanas (~3.5 meses)

---

## ⚠️ Matriz de Riesgos y Mitigaciones

| Fase | Riesgo | Probabilidad | Impacto | Mitigación | Owner |
|------|--------|--------------|---------|------------|-------|
| **0** | Script migración rompe build | Media | Alto | Testing exhaustive en fork | Tech Lead |
| **0** | Frontend deja de funcionar | Media | Alto | Feature flags, gradual migration | Frontend Lead |
| **1** | Breaking changes frontend | Alta | Medio | Feature flags, backward compat | Frontend Lead |
| **1** | Extensiones Token-2022 incompatibles | Baja | Alto | Testing devnet first | Solana Dev |
| **1** | Clawback regulatorio no funcional | Media | Crítico | Legal review, audit | Compliance Officer |
| **2** | CPI oracle falla en transfer | Media | Crítico | Fallback, grace periods | Solana Dev |
| **2** | Configuración dinámica insegura | Baja | Alto | Multi-sig authority | Security Engineer |
| **2** | Circuit breaker false positives | Media | Medio | Throttling, manual override | DevOps Lead |
| **3** | Pyth Network outages | Media | Alto | Circuit breaker, grace periods | Oracle Engineer |
| **3** | OFAC list outdated | Baja | Crítico | Auto-update mechanism | Compliance Officer |
| **3** | False positives sanctioned | Media | Medio | Appeal process | Legal Team |
| **4** | Bankrun inestable | Baja | Medio | Fallback solana-test-validator | QA Lead |
| **4** | Tests flaky | Media | Medio | Retries, deterministic fixtures | QA Lead |
| **4** | Coverage bajo | Alta | Bajo | Iteration incremental | All Devs |
| **5** | CI/CD flaky tests | Media | Medio | Retries, flaky detection | DevOps Lead |
| **5** | Deploy mainnet costoso | Baja | Crítico | Dry-run devnet first | Tech Lead |
| **5** | Rollback no funcional | Baja | Alto | Extensive testing | DevOps Lead |
| **6** | Whitepaper legal issues | Media | Alto | Legal review early | Legal Team |
| **6** | Docs inconsistentes | Alta | Bajo | Docs-as-code, linting | Docs Lead |
| **6** | Security audit delayed | Media | Alto | Multiple auditors | Security Lead |
| **7** | Critical vulnerability post-deploy | Baja | Crítico | Bug bounty, monitoring | Security Lead |

---

## 📈 Métricas de Éxito por Fase

| Fase | Métrica | Target | Actual | Status |
|------|---------|--------|--------|--------|
| **0** | Baseline audit complete | ✅ | ⏳ Pending | Not Started |
| **0** | Zero dead code | ✅ | ⏳ Pending | Not Started |
| **0** | Pre-commit hooks configured | ✅ | ⏳ Pending | Not Started |
| **1** | Token-2022 migration complete | ✅ | ⏳ Pending | Not Started |
| **1** | Clawback functional | ✅ | ⏳ Pending | Not Started |
| **1** | TransferHook enabled | ✅ | ⏳ Pending | Not Started |
| **2** | All compliance modules | ✅ | ⏳ Pending | Not Started |
| **2** | Emergency pause implemented | ✅ | ⏳ Pending | Not Started |
| **2** | Circuit breaker automatic | ✅ | ⏳ Pending | Not Started |
| **3** | Pyth oracle integrated | ✅ | ⏳ Pending | Not Started |
| **3** | PoR oracle multi-sig | ✅ | ⏳ Pending | Not Started |
| **3** | Compliance oracle OFAC | ✅ | ⏳ Pending | Not Started |
| **4** | Unit tests Mollusk 43+ | ✅ | ⏳ Pending | Not Started |
| **4** | Integration tests Bankrun 20+ | ✅ | ⏳ Pending | Not Started |
| **4** | E2E tests Playwright 8+ | ✅ | ⏳ Pending | Not Started |
| **4** | Coverage > 90% | ✅ | ⏳ Pending | Not Started |
| **5** | CI/CD < 5 min | ✅ | ⏳ Pending | Not Started |
| **5** | Txtx runbooks complete | ✅ | ⏳ Pending | Not Started |
| **5** | Surfpool integration | ✅ | ⏳ Pending | Not Started |
| **6** | 6+ ADRs documented | ✅ | ⏳ Pending | Not Started |
| **6** | Program docs complete | ✅ | ⏳ Pending | Not Started |
| **6** | MkDocs site public | ✅ | ⏳ Pending | Not Started |
| **6** | Security policy active | ✅ | ⏳ Pending | Not Started |
| **7** | Security audit passed | ✅ | ⏳ Pending | Not Started |
| **7** | Mainnet deployed | ✅ | ⏳ Pending | Not Started |

---

## 🎬 Metodología de Implementación - Resumen

### Enfoque Propuesto

1. **Iterativo por fases** con duración 1.5-3 semanas cada una
2. **Testing-driven development**: Cada cambio precedido de tests
3. **Incremental deployment**: Componentes individuales, no monolítico
4. **Automatización desde día 1**: txtx para cada fase
5. **Documentación en vivo**: ADRs durante implementación

### Ciclo de Trabajo por Fase

```
┌─────────────────────────────────────────────────────────────┐
│                   Ciclo de 2-3 Semanas                      │
├─────────────────────────────────────────────────────────────┤
│  Semana 1: Planning + Scaffolding                           │
│  ├── Day 1-2: Baseline verification                        │
│  ├── Day 3-4: Migration scripts + tooling                  │
│  └── Day 5-7: Documentation + validation                   │
│                                                             │
│  Semana 2-3: Implementation + Testing                       │
│  ├── Day 1-3: Core implementation                          │
│  ├── Day 4-5: Integration testing                          │
│  ├── Day 6-7: ADR documentation                            │
│  └── Day 8-10: Code review + merge                         │
│                                                             │
│  Day 11-12: Bug fixes + polish                             │
│  Day 13: Phase completion + handoff                         │
└─────────────────────────────────────────────────────────────┘
```

### Checklist de Inicio de Fase

```
[ ] Fase anterior completada y aprobada
[ ] Tests de regresión escritos (baseline)
[ ] Entorno de desarrollo configurado
[ ] Runbooks txtx actualizados
[ ] ADR de fase preparada
[ ] Stakeholders alineados
[ ] Timeline confirmado
[ ] Risks assessed + mitigations defined
```

### Checklist de Cierre de Fase

```
[ ] Todos criterios de aceptación cumplidos
[ ] Tests unitarios pasan (100%)
[ ] Tests integración pasan (100%)
[ ] Coverage report generado (> 90%)
[ ] CI/CD pipeline verde
[ ] Documentación actualizada (ADRs, docs)
[ ] Runbooks txtx probados
[ ] Código review completado
[ ] Deploy a devnet exitoso
[ ] Smoke tests post-deploy pasan
[ ] Stakeholders approval received
[ ] Handoff a siguiente fase documentado
```

---

## 📞 Roles y Responsabilidades

| Rol | Responsable | Fases de Intervención |
|-----|-------------|-----------------------|
| **Tech Lead** | Maximiliano | Todas las fases |
| **Solana Engineer** | TBD | Fases 1, 2, 3 |
| **Frontend Engineer** | TBD | Fases 1, 4 |
| **QA Engineer** | TBD | Fases 4, 5, 7 |
| **DevOps Engineer** | TBD | Fases 0, 5 |
| **Security Engineer** | TBD | Fases 2, 3, 6, 7 |
| **Compliance Officer** | TBD | Fases 2, 3, 7 |
| **Legal Counsel** | TBD | Fases 3, 6, 7 |
| **Documentation Lead** | TBD | Fases 0, 6 |

---

## 📝 Próximos Pasos Inmediatos

### Semana 1 (Fase 0)

1. **Day 1:**
   - [ ] Ejecutar auditoría estructural completa
   - [ ] Listar archivos morts/code dead
   - [ ] Crear plan de migración de estructura

2. **Day 2:**
   - [ ] Escribir script `migrate-structure.sh`
   - [ ] Testing en fork local
   - [ ] Backup de repositorio actual

3. **Day 3:**
   - [ ] Ejecutar migration script
   - [ ] Validar build `cargo build --workspace`
   - [ ] Validar frontend `npm install && npm run build`

4. **Day 4:**
   - [ ] Crear `.editorconfig`
   - [ ] Actualizar `.gitignore`
   - [ ] Configurar pre-commit hooks

5. **Day 5:**
   - [ ] Actualizar README.md
   - [ ] Crear CONTRIBUTING.md
   - [ ] Documentar baseline en `docs/baseline/`

6-7. **Weekend:**
   - [ ] Validación final Fase 0
   - [ ] Git commit final
   - [ ] Preparación Fase 1

---

## 🎯 Conclusión

Este plan de implementación transforma el repositorio actual (funcional pero obsoleto) en un protocolo RWA de nivel producción listo para adopción institucional. La metodología iterativa por fases garantiza:

✅ **Calidad:** Tests exhaustivos en cada etapa
✅ **Seguridad:** Auditorías continuas + bug bounty
✅ **Documentación:** ADRs + docs técnicas + operativas
✅ **Automatización:** CI/CD + txtx runbooks
✅ **Cumplimiento:** Oráculos + compliance modular
✅ **Mantenibilidad:** Token-2022 nativo + zero deuda técnica

**Timeline Total:** 12.5-14.5 semanas (~3-3.5 meses)
**Coste Estimado:** Mainnet deployment ~3 SOL + auditorías ~$100k-200k
**Riesgo Principal:** Migración gradual + testing exhaustivo mitigate risks

---

**Documento generado:** 21 de Diciembre de 2026
**Próxima revisión:** Al completar Fase 0
**Estado:** Aprobado para ejecución

---

*Este documento es parte del proyecto RWA Protocol Solana - github.com/rwa-protocol/rwa*
