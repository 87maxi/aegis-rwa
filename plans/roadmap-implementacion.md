# 🗺️ Roadmap Maestro de Desarrollo - RWA Protocol Solana

**Documento de Guía de Desarrollo Integral**
**Versión**: 1.0.0 | **Fecha**: Diciembre 21, 2026 | **Autor**: Maximiliano
**Repositorio**: `github.com/87maxi/rwa`

---

## 📋 Índice

1. [Resumen Ejecutivo](#1-resumen-ejecutivo)
2. [Estado Actual (Baseline)](#2-estado-actual-baseline)
3. [Estado Esperado (Target)](#3-estado-esperado-target)
4. [Fases del Roadmap](#4-fases-del-roadmap)
   - Fase 0: Preparación y Scaffolding
   - Fase 1: Migración a Token-2022
   - Fase 2: TransferHook y Compliance Modular
   - Fase 3: Oráculos (Pyth + PoR + Compliance)
   - Fase 4: Testing Moderno (Mollusk + Vitest + Bankrun)
   - Fase 5: Automatización con Txtx + CI/CD
   - Fase 6: Documentación y Auditoría
   - Fase 7: Mainnet Readiness
5. [Matriz de Dependencias](#5-matriz-de-dependencias)
6. [Timeline Sugerido](#6-timeline-sugerido)
7. [Riesgos y Mitigaciones](#7-riesgos-y-mitigaciones)

---

## 1. Resumen Ejecutivo

Este roadmap transforma el repositorio actual (un sistema funcional pero arquitectónicamente obsoleto para estándares RWA institucionales) en un protocolo de tokenización de activos del mundo real de nivel producción, siguiendo las mejores prácticas de Solana 2024-2026.

### 🎯 Objetivos Estratégicos

| Objetivo | Métrica de Éxito |
| :--- | :--- |
| **Modernización arquitectónica** | Migración completa a Token-2022 con extensiones |
| **Cumplimiento regulatorio** | Oráculos de PoR, precios y compliance integrados |
| **Calidad de código** | >90% cobertura, 0 warnings clippy, auditoría externa |
| **Developer Experience** | CI/CD < 5 min, tests < 10s, deploy con 1 comando |
| **Documentación profesional** | ADRs, runbooks, docs técnicas completas |

---

## 2. Estado Actual (Baseline)

### 2.1 Arquitectura Actual

```
rwa/
├── solana-rwa/
│   ├── programs/
│   │   ├── solana-rwa/              ⚠️ Programa custom (OBSOLETO)
│   │   ├── identity-registry/       ✅ Útil (mantener)
│   │   └── compliance-aggregator/   ⚠️ Necesita refactor a TransferHook
│   ├── tests/
│   │   ├── solana-rwa.ts            ⚠️ Mocha (lento)
│   │   └── security/                ✅ 42 tests SC-001 a SC-042
│   ├── deploy.sh                    ❌ A eliminar (reemplazar por txtx)
│   └── txtx.yml                     ⚠️ Configuración básica
├── web/                             ✅ Next.js 14 funcional
└── docs/                            ⚠️ Documentación parcial
```

### 2.2 Funcionalidades Implementadas

| Componente | Estado | Notas |
| :--- | :--- | :--- |
| Tokenización custom | ✅ Funcional | Pero obsoleto vs Token-2022 |
| Multi-token (token_id) | ✅ Funcional | Seeds `[b"token", owner, token_id]` |
| Mint/Burn/Transfer | ✅ Funcional | Con validaciones básicas |
| Freeze/Unfreeze | ✅ Funcional | Implementación custom |
| Agentes (RBAC) | ✅ Funcional | Owner, FreezeAuth, Agent, Holder |
| Identity Registry | ✅ Funcional | Registro KYC básico |
| Compliance Aggregator | ⚠️ Parcial | Verifica KYC pero reglas hardcodeadas |
| Frontend Next.js | ✅ Funcional | 3 páginas, wallet integration |

### 2.3 Funcionalidades Faltantes (Gap Analysis)

| Brecha | Impacto | Prioridad |
| :--- | :--- | :--- |
| ❌ Clawback/Forced Transfer | Legal/regulatorio | 🔴 Crítica |
| ❌ Oráculo de precios | Valuation RWA | 🔴 Crítica |
| ❌ Proof of Reserve | Garantía de respaldo | 🔴 Crítica |
| ❌ Compliance Oracle (OFAC) | Cumplimiento legal | 🔴 Crítica |
| ❌ Circuit Breaker | Seguridad operativa | 🟡 Alta |
| ❌ Corporate Actions (dividendos) | Utilidad RWA | 🟢 Media |
| ❌ Tests modernos (Mollusk/Bankrun) | DX y CI/CD | 🟡 Alta |
| ❌ Automatización txtx completa | Reproducibilidad | 🟡 Alta |
| ❌ Documentación ADR | Trazabilidad | 🟢 Media |

### 2.4 Deuda Técnica Identificada

- **Programa `solana-rwa` custom**: Duplica funcionalidad nativa de Token-2022
- **`deploy.sh`**: Reemplazado por `txtx` como estándar
- **Tests con Mocha**: Lentos, requieren validador externo
- **Compliance rules hardcodeadas**: No modulares
- **Archivos IDL en raíz**: Deberían generarse dinámicamente

---

## 3. Estado Esperado (Target)

### 3.1 Arquitectura Target

```
rwa/
├── .github/workflows/              🆕 CI/CD completo
├── programs/                        🔄 Reorganizado
│   ├── compliance-hook/            🆕 TransferHook para Token-2022
│   ├── identity-registry/          ✅ Refactorizado (mantenido)
│   ├── reserve-oracle/             🆕 PoR multi-sig
│   ├── compliance-oracle/          🆕 Lista de sanciones
│   └── pyth-mock/                  🆕 Mock para localnet
├── scripts/                         🆕 Scripts de utilidad
├── runbooks/                        🔄 Txtx runbooks completos
├── tests/
│   ├── unit/                       🆕 Tests Mollusk (Rust)
│   ├── integration/                🆕 Tests Vitest + Bankrun (TS)
│   └── e2e/                        🆕 Tests Playwright (UI)
├── mocks/fixtures/                  🆕 Datos de prueba
├── web/                             ✅ Next.js actualizado
└── docs/                            🆕 Documentación completa
    ├── strategy/                   🆕 ADRs, whitepaper
    ├── technical/                  🆕 Docs por programa
    ├── operations/                 🆕 Runbooks operativos
    └── development/                🆕 Guías para devs
```

### 3.2 Funcionalidades Target

| Componente | Estado Target | Herramienta |
| :--- | :--- | :--- |
| Tokenización | Token-2022 nativo | SPL Token Extensions |
| Clawback | `PermanentDelegate` | Extensión nativa |
| Transfer Hook | `compliance-hook` | Custom + Token-2022 |
| Price Oracle | Pyth Network | `pyth-sdk-solana` |
| PoR Oracle | Multi-sig custom | Anchor + 3-de-5 custodios |
| Compliance Oracle | Custom | Anchor + integración Chainalysis |
| Circuit Breaker | Emergency pause | Custom en compliance-hook |
| Tests unitarios | Mollusk | <10ms por test |
| Tests integración | Vitest + Bankrun | <2s por suite |
| Tests E2E | Playwright | Flujos UI críticos |
| Deploy | Txtx + Surfpool | 1 comando |
| CI/CD | GitHub Actions | <5 min completo |
| Docs | MkDocs Material | Auto-deploy en push |

---

## 4. Fases del Roadmap

### 🎯 FASE 0: Preparación y Scaffolding
**Duración**: 1 semana | **Dependencias**: Ninguna

#### 4.0.1 Objetivos
- Reorganizar estructura de directorios según estándar Anchor 1.0+
- Eliminar código muerto y archivos obsoletos
- Configurar herramientas modernas de desarrollo
- Establecer baseline de documentación

#### 4.0.2 Tópicos

| Tópico | Estado Actual | Estado Esperado |
| :--- | :--- | :--- |
| Estructura de directorios | Monolítica con `solana-rwa/` | Modular con `programs/` |
| Programa custom `solana-rwa` | ✅ Implementado | ❌ Eliminado |
| `deploy.sh` | ✅ Implementado | ❌ Eliminado |
| Archivos IDL en raíz | ✅ Presentes | ❌ Generados dinámicamente |
| Workspace Cargo.toml | Básico | Optimizado con features |
| Git hooks (pre-commit) | ❌ No existen | ✅ Con `cargo fmt` + `clippy` |
| `.editorconfig` | ❌ No existe | ✅ Configurado |
| `.gitignore` | Básico | Completo (incluye `.anchor/`, `target/`) |

#### 4.0.3 Criterios de Aceptación

```gherkin
Feature: Fase 0 - Scaffolding
  Scenario: Estructura reorganizada
    Given el repositorio actual
    When se ejecuta la migración de estructura
    Then existe directorio programs/ con 3 programas
    And no existe directorio solana-rwa/programs/solana-rwa/
    And no existe archivo deploy.sh
    And Cargo.toml workspace está configurado correctamente

  Scenario: Código muerto eliminado
    Given el repositorio actual
    When se ejecuta la limpieza
    Then no existen archivos IDL en la raíz
    And no existen referencias al programa solana-rwa custom
    And git status está limpio

  Scenario: Herramientas configuradas
    Given un desarrollador nuevo
    When clona el repositorio
    Then puede ejecutar `cargo build` sin errores
    And puede ejecutar `npm install` en web/ sin errores
    And pre-commit hook funciona correctamente
```

#### 4.0.4 Métodos de Test
- **Validación estructural**: Script bash que verifica existencia/ausencia de archivos
- **Build verification**: `cargo build --workspace` sin errores
- **Lint verification**: `cargo clippy -- -D warnings` sin warnings
- **Frontend build**: `npm run build` en web/ sin errores

#### 4.0.5 Entregables
- [ ] Nueva estructura de directorios committeada
- [ ] README.md actualizado con nueva estructura
- [ ] `.gitignore` completo
- [ ] Pre-commit hooks configurados
- [ ] Script de validación de estructura

---

### 🎯 FASE 1: Migración a Token-2022
**Duración**: 2 semanas | **Dependencias**: Fase 0

#### 4.1.1 Objetivos
- Reemplazar el programa custom `solana-rwa` por Token-2022
- Habilitar extensiones críticas: `PermanentDelegate`, `TransferHook`, `MintCloseAuthority`
- Mantener compatibilidad con frontend existente
- Preservar funcionalidad multi-token

#### 4.1.2 Tópicos

| Tópico | Estado Actual | Estado Esperado |
| :--- | :--- | :--- |
| Programa emisor | Custom `solana-rwa` | Token-2022 SPL |
| Clawback | ❌ No existe | ✅ `PermanentDelegate` |
| Transfer Hook | ❌ No existe | ✅ Extensión habilitada |
| Mint close authority | ❌ No existe | ✅ Extensión habilitada |
| Freeze authority | Custom PDA | Nativa de Token-2022 |
| Multi-token | `token_id` en PDA | Múltiples mints Token-2022 |
| Frontend compatibility | Usa programa custom | Usa `@solana/spl-token` |

#### 4.1.3 Criterios de Aceptación

```gherkin
Feature: Fase 1 - Token-2022 Migration
  Scenario: Token creado con extensiones
    Given un administrador con SOL
    When ejecuta el script de creación de token
    Then se crea un mint Token-2022
    And tiene extensión PermanentDelegate habilitada
    And tiene extensión TransferHook habilitada
    And tiene extensión MintCloseAuthority habilitada
    And el delegate es la wallet del administrador

  Scenario: Clawback funcional
    Given un token Token-2022 con PermanentDelegate
    And un holder con 1000 tokens
    When el delegate ejecuta forced_transfer
    Then los tokens se mueven a la cuenta de custodia
    And el balance del holder queda en 0
    And se emite evento ClawbackExecuted

  Scenario: TransferHook invocable
    Given un token Token-2022 con TransferHook
    When se ejecuta una transferencia
    Then el programa hook es invocado vía CPI
    And la transferencia se completa si el hook retorna success

  Scenario: Frontend actualizado
    Given el frontend Next.js
    When se conecta a la wallet
    Then puede crear tokens Token-2022
    And puede ejecutar clawback
    And puede consultar balances correctamente
```

#### 4.1.4 Métodos de Test
- **Bankrun tests**: Creación de token con extensiones
- **Bankrun tests**: Clawback funcional
- **Bankrun tests**: TransferHook invocación
- **Playwright E2E**: Flujo completo de creación de token en UI

#### 4.1.5 Entregables
- [ ] Script `scripts/create-token-2022.ts`
- [ ] Programa `compliance-hook` (inicial, vacío)
- [ ] Frontend actualizado para Token-2022
- [ ] ADR-001: Migración a Token-2022
- [ ] Tests Bankrun para Token-2022

---

### 🎯 FASE 2: TransferHook y Compliance Modular
**Duración**: 2 semanas | **Dependencias**: Fase 1

#### 4.2.1 Objetivos
- Implementar `compliance-hook` como TransferHook compatible con Token-2022
- Modularizar reglas de compliance (KYC, límites, vesting)
- Integrar con `identity-registry` existente
- Implementar circuit breaker (emergency pause)

#### 4.2.2 Tópicos

| Tópico | Estado Actual | Estado Esperado |
| :--- | :--- | :--- |
| Compliance aggregator | Registro pasivo | TransferHook activo |
| Reglas de compliance | Hardcodeadas | Modulares y configurables |
| KYC verification | Básica | CPI a identity-registry |
| Emergency pause | ❌ No existe | ✅ Implementado |
| Configuración dinámica | ❌ No existe | ✅ PDA de configuración |
| Módulos de compliance | ❌ No existen | ✅ KYC, límites, vesting |

#### 4.2.3 Criterios de Aceptación

```gherkin
Feature: Fase 2 - TransferHook Compliance
  Scenario: Transferencia rechazada sin KYC
    Given un token con TransferHook activo
    And un sender sin identidad registrada
    When intenta transferir tokens
    Then la transacción falla con error "IdentityNotVerified"
    And se emite evento TransferBlocked

  Scenario: Transferencia aceptada con KYC válido
    Given un token con TransferHook activo
    And sender y receiver con identidades válidas
    When intenta transferir tokens
    Then la transacción se ejecuta exitosamente
    And se emite evento TransferValidated

  Scenario: Emergency pause activado
    Given el admin del hook
    When ejecuta emergency_pause
    Then todas las transferencias son bloqueadas
    And se emite evento EmergencyPauseActivated

  Scenario: Configuración dinámica actualizada
    Given el admin del hook
    When ejecuta update_config con nuevos límites
    Then el PDA de configuración se actualiza
    And las nuevas reglas aplican en la siguiente transferencia

  Scenario: Módulo de límites de balance
    Given un receptor con balance cercano al límite
    When intenta recibir tokens que exceden el límite
    Then la transacción falla con "BalanceLimitExceeded"

  Scenario: Módulo de vesting
    Given tokens con período de vesting activo
    When el holder intenta transferir antes del vesting
    Then la transacción falla con "VestingLocked"
```

#### 4.2.4 Métodos de Test
- **Mollusk**: Tests unitarios de cada módulo de compliance
- **Bankrun**: Tests de integración del TransferHook
- **Bankrun**: Tests de emergency pause
- **Playwright**: Flujo de KYC + transferencia en UI

#### 4.2.5 Entregables
- [ ] Programa `compliance-hook` completo
- [ ] Módulos: KYC, balance limits, vesting
- [ ] Emergency pause implementado
- [ ] PDA de configuración dinámica
- [ ] ADR-002: Diseño del TransferHook
- [ ] Tests Mollusk + Bankrun

---

### 🎯 FASE 3: Oráculos (Pyth + PoR + Compliance)
**Duración**: 3 semanas | **Dependencias**: Fase 2

#### 4.3.1 Objetivos
- Integrar Pyth Network para precios en tiempo real
- Implementar reserve oracle con multi-sig 3-de-5
- Implementar compliance oracle con listas de sanciones
- Integrar todos los oráculos en el TransferHook
- Implementar circuit breaker ante fallos de oráculo

#### 4.3.2 Tópicos

| Tópico | Estado Actual | Estado Esperado |
| :--- | :--- | :--- |
| Price Oracle | ❌ No existe | ✅ Pyth Network integrado |
| Pyth Mock (localnet) | ❌ No existe | ✅ Programa mock |
| Reserve Oracle | ❌ No existe | ✅ Multi-sig 3-de-5 |
| Compliance Oracle | ❌ No existe | ✅ Lista de sanciones |
| Circuit breaker | ❌ No existe | ✅ Automático ante fallos |
| Freshness validation | ❌ No existe | ✅ Timestamp checking |
| Confidence validation | ❌ No existe | ✅ Interval checking |

#### 4.3.3 Criterios de Aceptación

```gherkin
Feature: Fase 3 - Oráculos
  Scenario: Precio Pyth válido
    Given un precio Pyth con freshness < 60s
    And confidence < 5%
    When se valida en TransferHook
    Then la validación pasa

  Scenario: Precio Pyth stale
    Given un precio Pyth con freshness > 60s
    When se valida en TransferHook
    Then la transferencia falla con "StalePrice"
    And se emite evento PriceOracleStale

  Scenario: Precio Pyth baja confianza
    Given un precio Pyth con confidence > 5%
    When se valida en TransferHook
    Then la transferencia falla con "LowPriceConfidence"

  Scenario: PoR con quorum alcanzado
    Given 3 de 5 custodios firman una attestation
    When se ejecuta update_reserve_proof
    Then el PDA de reservas se actualiza
    And se emite evento ReserveAttestationUpdated

  Scenario: PoR reservas insuficientes
    Given reservas = 900,000
    And total_supply = 950,000
    When se intenta transferir
    Then falla con "InsufficientReserves"

  Scenario: PoR attestation expirada
    Given última attestation hace 48h
    And max_staleness = 24h
    When se intenta transferir
    Then falla con "ExpiredAttestation"

  Scenario: Wallet sancionada
    Given una wallet en la lista OFAC
    When intenta recibir tokens
    Then falla con "SanctionedWallet"
    And se emite evento ComplianceViolation

  Scenario: Circuit breaker automático
    Given Pyth feed caído (no actualiza)
    When se intenta transferir
    Then falla con "OracleUnavailable"
    And se activa automáticamente el pause

  Scenario: Pyth Mock en localnet
    Given entorno localnet
    When se inicializa Pyth Mock
    Then se puede simular cualquier escenario de precio
    And los tests funcionan sin red externa
```

#### 4.3.4 Métodos de Test
- **Mollusk**: Tests de validación de precios (freshness, confidence)
- **Mollusk**: Tests de multi-sig de PoR
- **Mollusk**: Tests de listas de sanciones
- **Bankrun**: Tests de integración de los 3 oráculos
- **Bankrun**: Tests de circuit breaker
- **Pyth Mock**: Simulación de escenarios extremos

#### 4.3.5 Entregables
- [ ] Programa `reserve-oracle` completo
- [ ] Programa `compliance-oracle` completo
- [ ] Programa `pyth-mock` para localnet
- [ ] Integración en `compliance-hook`
- [ ] Circuit breaker automático
- [ ] ADR-003: Arquitectura de oráculos
- [ ] Tests Mollusk + Bankrun completos
- [ ] Runbooks txtx para inicialización de oráculos

---

### 🎯 FASE 4: Testing Moderno (Mollusk + Vitest + Bankrun)
**Duración**: 2 semanas | **Dependencias**: Fase 3 (paralelizable con Fase 2-3)

#### 4.4.1 Objetivos
- Migrar todos los tests de Mocha a Vitest + Bankrun
- Implementar suite completa de tests Mollusk
- Configurar tests E2E con Playwright
- Alcanzar >90% cobertura de código
- Optimizar tiempo de CI/CD (<5 min)

#### 4.4.2 Tópicos

| Tópico | Estado Actual | Estado Esperado |
| :--- | :--- | :--- |
| Tests TS | Mocha + Chai | Vitest + Bankrun |
| Tests Rust | `cargo test` básico | Mollusk completo |
| Tests E2E | ❌ No existen | ✅ Playwright |
| Cobertura | ~60% estimada | >90% |
| Tiempo de tests | 30-90s | <10s unit, <2s integra |
| Fixtures | ❌ No estructurados | ✅ En `tests/fixtures/` |
| CI integration | ❌ Manual | ✅ GitHub Actions |

#### 4.4.3 Criterios de Aceptación

```gherkin
Feature: Fase 4 - Testing Moderno
  Scenario: Tests unitarios Mollusk
    Given el programa compliance-hook
    When se ejecutan tests unitarios
    Then corren 43+ tests en < 5 segundos
    And cobertura > 90%
    And todos pasan sin validador externo

  Scenario: Tests integración Bankrun
    Given todos los programas desplegados
    When se ejecutan tests de integración
    Then corren 20+ tests en < 10 segundos
    And simulan flujos completos multi-programa
    And todos pasan

  Scenario: Tests E2E Playwright
    Given el frontend corriendo
    When se ejecutan tests E2E
    Then validan 8+ flujos críticos de UI
    And simulan conexión de wallet
    And todos pasan en < 30 segundos

  Scenario: Matriz de cobertura
    Given todos los programas
    When se genera reporte de cobertura
    Then compliance-hook tiene >95%
    And reserve-oracle tiene >90%
    And compliance-oracle tiene >90%
    And identity-registry tiene >90%

  Scenario: Escenarios de seguridad cubiertos
    Given la suite de tests
    When se revisa la matriz de cobertura
    Then todos los errores ErrorCode tienen tests
    And todos los vectores de ataque SC-xxx tienen tests
    And edge cases están cubiertos

  Scenario: CI/CD rápido
    Given un PR nuevo
    When se ejecuta el pipeline
    Then todos los tests corren en < 5 minutos
    And reportes de cobertura se generan
    And artifacts se suben
```

#### 4.4.4 Métodos de Test
- **Mollusk**: Todos los programas Anchor (unit tests)
- **Vitest + Bankrun**: Tests de integración TS
- **Playwright**: Tests E2E de UI
- **Coverage tools**: `cargo llvm-cov` para Rust, `vitest --coverage` para TS
- **Security tests**: Matriz SC-001 a SC-042 migrada a nuevos frameworks

#### 4.4.5 Entregables
- [ ] Suite Mollusk completa (43+ tests)
- [ ] Suite Vitest + Bankrun (20+ tests)
- [ ] Suite Playwright (8+ tests)
- [ ] Fixtures estructurados en `tests/fixtures/`
- [ ] Reportes de cobertura automáticos
- [ ] ADR-004: Estrategia de testing
- [ ] Documentación de cómo correr tests

---

### 🎯 FASE 5: Automatización con Txtx + CI/CD
**Duración**: 1.5 semanas | **Dependencias**: Fase 4

#### 4.5.1 Objetivos
- Migrar `deploy.sh` a runbooks txtx completos
- Configurar Surfpool para desarrollo local
- Implementar CI/CD completo en GitHub Actions
- Automatizar despliegue a devnet/mainnet
- Implementar verificaciones automáticas pre-deploy

#### 4.5.2 Tópicos

| Tópico | Estado Actual | Estado Esperado |
| :--- | :--- | :--- |
| Deploy script | `deploy.sh` manual | Txtx runbooks |
| Surfpool | ❌ No usado | ✅ Validador local |
| txtx.yml | Básico | Completo con environments |
| Runbooks | 3 básicos | 10+ completos |
| CI/CD | ❌ No existe | ✅ GitHub Actions |
| Deploy devnet | Manual | 1 comando |
| Deploy mainnet | ❌ No existe | ✅ Con verificaciones |
| Verificaciones pre-deploy | ❌ Manuales | ✅ Automatizadas |

#### 4.5.3 Criterios de Aceptación

```gherkin
Feature: Fase 5 - Automatización
  Scenario: Despliegue local con Surfpool
    Given un desarrollador
    When ejecuta `surfpool start --no-deploy`
    Then el validador local inicia en < 5s
    And está listo para recibir transacciones

  Scenario: Despliegue local con txtx
    Given Surfpool corriendo
    When ejecuta `txtx run runbooks/full-deploy.tx --env localnet`
    Then todos los programas se despliegan
    And todos los PDAs se inicializan
    And los oráculos se configuran
    And el sistema está listo para usar

  Scenario: CI/CD en PR
    Given un PR nuevo
    When se abre el PR
    Then GitHub Actions ejecuta:
      | Paso | Tiempo máximo |
      | cargo fmt --check | 30s |
      | cargo clippy | 1min |
      | cargo test-sbf (Mollusk) | 2min |
      | npm install (web) | 1min |
      | vitest run | 1min |
      | playwright test | 1min |
    And el PR puede mergearse si todo pasa

  Scenario: Deploy a devnet
    Given el código en main
    When ejecuta `txtx run runbooks/deploy-devnet.tx`
    Then los programas se despliegan a devnet
    And los PDAs se inicializan
    And el frontend apunta a devnet
    And el sistema es usable públicamente

  Scenario: Verificaciones pre-mainnet
    Given el código listo para mainnet
    Cuando se ejecuta el pipeline de mainnet
    Entonces se verifican:
      - Auditoría de seguridad completada
      - Tests E2E pasan
      - Cobertura > 90%
      - 0 warnings clippy
      - Runbooks probados en devnet
    Y solo entonces se permite deploy

  Scenario: Rollback automatizado
    Given un deploy fallido en devnet
    When se detecta el fallo
    Then el runbook ejecuta rollback automáticamente
    And se notifica al equipo
    And se preservan logs para debugging
```

#### 4.5.4 Métodos de Test
- **Txtx dry-run**: Validación de runbooks sin ejecutar
- **Surfpool tests**: Verificación de despliegue local
- **GitHub Actions**: CI/CD completo en cada PR
- **Devnet smoke tests**: Verificación post-deploy automática

#### 4.5.5 Entregables
- [ ] Runbooks txtx completos (deploy, init, rollback)
- [ ] Configuración de Surfpool
- [ ] GitHub Actions workflows (CI, deploy-devnet, deploy-mainnet)
- [ ] Scripts de verificación pre-deploy
- [ ] ADR-005: Automatización con Txtx
- [ ] Documentación operativa de despliegue

---

### 🎯 FASE 6: Documentación y Auditoría
**Duración**: 2 semanas | **Dependencias**: Fase 5 (paralelizable parcialmente)

#### 4.6.1 Objetivos
- Completar documentación técnica, estratégica y operativa
- Preparar para auditoría de seguridad externa
- Implementar MkDocs para documentación pública
- Documentar todos los ADRs tomados
- Crear guía de onboarding para nuevos desarrolladores

#### 4.6.2 Tópicos

| Tópico | Estado Actual | Estado Esperado |
| :--- | :--- | :--- |
| ADRs | ❌ No existen | ✅ 6+ ADRs documentados |
| Docs técnicas por programa | Parcial | ✅ Completas |
| Docs operativas | ❌ No existen | ✅ Runbooks, incidentes |
| Docs desarrollo | README básico | ✅ Onboarding completo |
| MkDocs | ❌ No existe | ✅ Site público |
| Whitepaper | ❌ No existe | ✅ Completo |
| Security policy | ❌ No existe | ✅ SECURITY.md |
| API reference | ❌ No existe | ✅ Auto-generada |

#### 4.6.3 Criterios de Aceptación

```gherkin
Feature: Fase 6 - Documentación
  Scenario: ADRs completos
    Given el proyecto
    When se revisa la documentación
    Then existen ADRs para:
      - Token-2022 migration
      - TransferHook design
      - Oracle architecture
      - Testing strategy
      - Txtx automation
      - Multi-sig design
    And cada ADR tiene contexto, decisión y consecuencias

  Scenario: Docs técnicas por programa
    Given cada programa Anchor
    When se revisa su documentación
    Then tiene:
      - Propósito y contexto
      - Cuentas PDA con seeds
      - Instrucciones con permisos y CUs
      - Errores con códigos
      - Eventos emitidos
      - Tests y cobertura
      - Dependencias externas

  Scenario: MkDocs público
    Given la documentación completa
    When se ejecuta `mkdocs build`
    Then se genera un site estático
    And se deploya automáticamente en push a main
    And es navegable y buscable

  Scenario: Onboarding de nuevo dev
    Given un desarrollador nuevo
    When sigue GETTING_STARTED.md
    Then puede tener el entorno local corriendo en < 1 hora
    And puede correr todos los tests
    And puede hacer su primer PR

  Scenario: Preparación para auditoría
    Given el código listo para auditar
    When se prepara el package para auditor
    Then incluye:
      - Todos los programas con comentarios
      - Documentación de arquitectura
      - Tests de seguridad (SC-xxx)
      - Threat model documentado
      - Lista de dependencias con versiones
    And el auditor puede empezar en < 1 día

  Scenario: Security policy
    Given el proyecto público
    When se revisa SECURITY.md
    Then tiene:
      - Política de divulgación de vulnerabilidades
      - Contactos de seguridad
      - Bug bounty (si aplica)
      - Historial de auditorías
```

#### 4.6.4 Métodos de Test
- **Link checker**: Verificar que no hay links rotos en docs
- **MkDocs build**: Verificar que el site compila
- **Onboarding test**: Nuevo dev sigue la guía y da feedback
- **Audit package review**: Auditor interno revisa el package

#### 4.6.5 Entregables
- [ ] 6+ ADRs documentados
- [ ] Docs técnicas por programa
- [ ] MkDocs configurado y deployado
- [ ] Whitepaper completo
- [ ] SECURITY.md
- [ ] GETTING_STARTED.md
- [ ] Package de auditoría preparado
- [ ] API reference auto-generada

---

### 🎯 FASE 7: Mainnet Readiness
**Duración**: 2 semanas | **Dependencias**: Fase 6

#### 4.7.1 Objetivos
- Completar auditoría de seguridad externa
- Implementar recomendaciones de auditoría
- Ejecutar bug bounty (si aplica)
- Preparar plan de lanzamiento mainnet
- Implementar monitoreo y alertas
- Ejecutar dry-run de mainnet

#### 4.7.2 Tópicos

| Tópico | Estado Actual | Estado Esperado |
| :--- | :--- | :--- |
| Auditoría externa | ❌ No hecha | ✅ OtterSec/Neodyme |
| Recomendaciones auditoría | N/A | ✅ Todas implementadas |
| Bug bounty | ❌ No existe | ✅ Opcional en Immunefi |
| Monitoreo | ❌ No existe | ✅ Grafana + Datadog |
| Alertas | ❌ No existen | ✅ PagerDuty/Discord |
| Mainnet dry-run | ❌ No existe | ✅ Ejecutado |
| Plan de lanzamiento | ❌ No existe | ✅ Documentado |
| Incident response | ❌ No existe | ✅ Probado |

#### 4.7.3 Criterios de Aceptación

```gherkin
Feature: Fase 7 - Mainnet Readiness
  Scenario: Auditoría completada
    Given el código auditado
    When se recibe el reporte final
    Then no hay vulnerabilidades críticas
    And no hay vulnerabilidades altas sin mitigar
    And todas las recomendaciones están implementadas
    And el reporte es público

  Scenario: Monitoreo en producción
    Given el sistema en mainnet
    Cuando se monitorea
    Entonces existen dashboards para:
      - Transacciones por segundo
      - Errores por tipo
      - Estado de oráculos (freshness, confidence)
      - Uso de PDAs críticos
      - Salud de programas

  Scenario: Alertas configuradas
    Given el sistema en mainnet
    Cuando ocurre un incidente
    Entonces se alerta en < 1 minuto para:
      - Oráculo stale
      - Circuit breaker activado
      - Error rate > 1%
      - Programa no responsive
    And el equipo de guardia es notificado

  Scenario: Mainnet dry-run exitoso
    Given el plan de lanzamiento
    Cuando se ejecuta el dry-run
    Then todos los pasos se completan sin errores
    And el rollback funciona correctamente
    And el equipo conoce el procedimiento

  Scenario: Incident response probado
    Given el plan de incidentes
    Cuando se simula un incidente
    Then el equipo responde en < 15 minutos
    And el procedimiento se ejecuta correctamente
    And la comunicación a usuarios es clara

  Scenario: Lanzamiento mainnet
    Given todo lo anterior completado
    Cuando se ejecuta el lanzamiento
    Then el sistema es usable públicamente
    And la documentación pública está actualizada
    And el status page está operativo
    And el soporte está disponible
```

#### 4.7.4 Métodos de Test
- **Auditoría externa**: OtterSec, Neodyme o similar
- **Bug bounty**: Immunefi (opcional)
- **Chaos engineering**: Simulación de fallos de oráculo
- **Load testing**: Simulación de alta carga
- **Dry-run**: Ensayo completo del lanzamiento
- **Tabletop exercise**: Simulación de incidentes con el equipo

#### 4.7.5 Entregables
- [ ] Reporte de auditoría pública
- [ ] Implementación de recomendaciones
- [ ] Dashboards de monitoreo
- [ ] Sistema de alertas
- [ ] Plan de lanzamiento documentado
- [ ] Status page operativa
- [ ] Incident response playbook probado
- [ ] Anuncio público de lanzamiento

---

## 5. Matriz de Dependencias

```
Fase 0 ──────┬──────► Fase 1 ──────┬──────► Fase 2 ──────┬──────► Fase 3
(Scaffolding)│     (Token-2022)   │    (TransferHook)  │     (Oráculos)
             │                    │                    │
             │                    │                    ▼
             │                    │              Fase 4 (Tests)
             │                    │                    │
             │                    │                    ▼
             │                    └──────────────► Fase 5 (Txtx + CI/CD)
             │                                        │
             │                                        ▼
             └──────────────────────────────────► Fase 6 (Documentación)
                                                  │
                                                  ▼
                                            Fase 7 (Mainnet)
```

### Dependencias Críticas

| Fase | Depende de | Bloquea |
| :--- | :--- | :--- |
| Fase 0 | Nada | Todas las demás |
| Fase 1 | Fase 0 | Fase 2, 3 |
| Fase 2 | Fase 1 | Fase 3, 4 |
| Fase 3 | Fase 2 | Fase 4, 5 |
| Fase 4 | Fase 3 | Fase 5, 7 |
| Fase 5 | Fase 4 | Fase 6, 7 |
| Fase 6 | Fase 5 | Fase 7 |
| Fase 7 | Fase 6 | Lanzamiento |

### Paralelización Posible

- **Fase 4** puede comenzar parcialmente durante Fase 2-3 (tests de componentes individuales)
- **Fase 6** puede comenzar parcialmente durante Fase 5 (documentación incremental)

---

## 6. Timeline Sugerido

### Cronograma Total: 15.5 semanas (~4 meses)

| Semana | Fase | Hito Principal |
| :--- | :--- | :--- |
| 1 | Fase 0 | Scaffolding completo |
| 2-3 | Fase 1 | Token-2022 migrado |
| 4-5 | Fase 2 | TransferHook funcional |
| 6-8 | Fase 3 | Oráculos integrados |
| 9-10 | Fase 4 | Testing moderno completo |
| 11-12 | Fase 5 | Automatización completa |
| 13-14 | Fase 6 | Documentación completa |
| 15 | Fase 7 | Mainnet readiness |
| 16 | Lanzamiento | Mainnet público |

### Milestones Críticos

| Milestone | Semana | Criterio de Éxito |
| :--- | :--- | :--- |
| **M1: Base moderna** | 3 | Token-2022 funcionando con clawback |
| **M2: Compliance completo** | 5 | TransferHook con todos los módulos |
| **M3: Oráculos integrados** | 8 | Los 3 oráculos validando transfers |
| **M4: Calidad garantizada** | 10 | >90% cobertura, CI/CD < 5min |
| **M5: Deploy automatizado** | 12 | 1 comando para deploy completo |
| **M6: Auditoría pasada** | 14 | Reporte público sin críticos |
| **M7: Mainnet live** | 16 | Sistema público operativo |

---

## 7. Riesgos y Mitigaciones

### 7.1 Matriz de Riesgos

| Riesgo | Probabilidad | Impacto | Mitigación |
| :--- | :--- | :--- | :--- |
| **Token-2022 incompatibilidad con frontend** | Media | Alto | Migración gradual con feature flags |
| **Pyth no tiene feed para el activo** | Media | Alto | Switchboard como fallback |
| **Auditoría encuentra críticos** | Media | Crítico | Buffer de 2 semanas post-auditoría |
| **Multi-sig de custodios operativo** | Alta | Medio | Automatización con scripts de firma |
| **Performance de TransferHook** | Baja | Alto | Optimización de CUs, benchmarks |
| **Txtx inestable en mainnet** | Baja | Alto | Fallback a scripts manuales documentados |
| **Scope creep en funcionalidades** | Alta | Medio | Roadmap congelado, solo bugs críticos |
| **Delegación de claves de custodio** | Media | Crítico | HSM, procedimientos estrictos |

### 7.2 Plan de Contingencia

#### Si Token-2022 falla en producción:
1. Mantener programa custom como fallback
2. Rollback automático vía txtx
3. Comunicación inmediata a usuarios

#### Si auditoría encuentra críticos:
1. Buffer de 2 semanas para fixes
2. Re-auditoría de cambios
3. Postergar lanzamiento si es necesario

#### Si oráculos fallan:
1. Circuit breaker automático
2. Modo degradado (solo transfers básicas)
3. Procedimiento de recovery documentado

### 7.3 Criterios de Go/No-Go para Mainnet

**Go** (todos deben cumplirse):
- ✅ Auditoría externa sin críticos/altos abiertos
- ✅ Cobertura de tests >90%
- ✅ 0 warnings clippy
- ✅ CI/CD pasando 100%
- ✅ Dry-run de mainnet exitoso
- ✅ Incident response probado
- ✅ Monitoreo y alertas operativos
- ✅ Documentación pública completa
- ✅ Equipo de soporte listo
- ✅ Legal/compliance aprobó lanzamiento

**No-Go** (cualquiera detiene el lanzamiento):
- ❌ Críticos de auditoría abiertos
- ❌ Tests fallidos
- ❌ Performance degradation
- ❌ Incident response no probado
- ❌ Documentación incompleta

---

## 8. Métricas de Éxito del Roadmap

### 8.1 KPIs Técnicos

| KPI | Target | Medición |
| :--- | :--- | :--- |
| Cobertura de tests | >90% | cargo llvm-cov, vitest --coverage |
| Tiempo de CI/CD | <5 min | GitHub Actions logs |
| Tiempo de tests unit | <10s | Mollusk output |
| Tiempo de tests integra | <2s | Bankrun output |
| Warnings clippy | 0 | cargo clippy |
| Tamaño de programas | < 100KB cada uno | anchor build output |
| CUs por transferencia | < 100,000 | Test logs |

### 8.2 KPIs de Proceso

| KPI | Target | Medición |
| :--- | :--- | :--- |
| PRs con docs actualizadas | 100% | PR template checklist |
| ADRs por decisión arquitectónica | 100% | docs/strategy/ |
| Tiempo de onboarding nuevo dev | <1 día | Feedback de nuevos devs |
| Bugs críticos en producción | 0 | Issue tracker |
| Tiempo de respuesta a incidentes | <15 min | PagerDuty logs |

### 8.3 KPIs de Producto

| KPI | Target | Medición |
| :--- | :--- | :--- |
| Uptime | >99.9% | Monitoreo |
| Latencia de transferencia | <1s | Explorer |
| Costo por transferencia | <$0.01 | Explorer |
| Número de tokens creados | >10 en primer mes | Contador on-chain |
| Número de transfers/día | >100 en primer mes | Contador on-chain |

---

## 9. Anexos

### 9.1 Glosario de Términos

| Término | Definición |
| :--- | :--- |
| **RWA** | Real World Asset - Activo del mundo real tokenizado |
| **Token-2022** | Estándar SPL con extensiones para tokens programables |
| **TransferHook** | Mecanismo de Token-2022 para ejecutar lógica en transfers |
| **PermanentDelegate** | Extensión que permite clawback de tokens |
| **PoR** | Proof of Reserve - Verificación de respaldo de activos |
| **PDA** | Program Derived Address - Cuentas derivadas de programas |
| **CPI** | Cross-Program Invocation - Llamadas entre programas |
| **Mollusk** | Framework de tests unitarios para SVM |
| **Bankrun** | Entorno de tests para Solana en memoria |
| **Txtx** | IaC para Solana, similar a Terraform |
| **Surfpool** | Validador local optimizado para desarrollo |
| **ADR** | Architecture Decision Record |

### 9.2 Referencias Externas

- [Solana Token Extensions Documentation](https://solana.com/developers/guides/token-extensions)
- [Pyth Network Documentation](https://docs.pyth.network/)
- [Anchor Framework Book](https://www.anchor-lang.com/)
- [Mollusk GitHub](https://github.com/anza-xyz/mollusk)
- [Txtx Documentation](https://docs.txtx.abc/)
- [Surfpool Documentation](https://docs.surfpool.app/)

### 9.3 Contacto y Escalación

| Rol | Nombre | Contacto |
| :--- | :--- | :--- |
| Tech Lead | Maximiliano | [maxi@...] |
| Security | [Por definir] | [security@...] |
| Compliance | [Por definir] | [compliance@...] |
| Auditor externo | [OtterSec/Neodyme] | [auditor@...] |

---

## 📝 Notas Finales

Este roadmap es un **documento vivo** que debe actualizarse conforme el proyecto evoluciona. Cada fase debe revisarse al inicio del sprint correspondiente para ajustar estimaciones y criterios según el aprendizaje obtenido.

### Principios Rectores

1. **Iterativo sobre cascada**: Cada fase entrega valor incremental
2. **Calidad sobre velocidad**: No avanzar si la fase anterior no cumple criterios
3. **Documentación como código**: Docs se actualizan junto con el código
4. **Automatización sobre manual**: Si se hace 2 veces, automatizar
5. **Seguridad por diseño**: No es una fase, es un principio transversal

### Próximo Paso Inmediato

**Iniciar Fase 0** - Preparación y Scaffolding:
1. Crear branch `feature/phase-0-scaffolding`
2. Ejecutar reorganización de directorios
3. Eliminar código muerto
4. Configurar herramientas
5. PR con checklist completo de criterios de aceptación

---

**Fin del Documento**

*Este roadmap fue generado el 21 de diciembre de 2026 como guía integral para la evolución del protocolo RWA sobre Solana. Todas las estimaciones asumen un desarrollador senior dedicado al proyecto full-time.*
