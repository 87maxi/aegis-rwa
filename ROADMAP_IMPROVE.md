# 🗺️ ROADMAP EXHAUSTIVO DE IMPLEMENTACIÓN AEGIS
## Auditoría de Estado Actual + Plan Evolutivo Jerárquico

---

## 📊 PARTE 1: AUDITORÍA DEL ESTADO ACTUAL (CONSISTENCIA Y DEUDA TÉCNICA)

### 1.1 Auditoría de `aegis_cosmos` (CosmWasm)

| Componente | Estado | Tests | Deuda Técnica Crítica |
| :--- | :--- | :--- | :--- |
| `identity-registry` | ✅ Funcional | 6/6 | Sin integración con `merkle-anchor` automática |
| `credential-issuer` | ✅ Funcional | 4/4 | Aislado del flujo de verificación |
| `revocation-registry` | ⚠️ Parcial | 1/1 | Acoplado a `credential-issuer` vía query |
| `merkle-anchor` | ✅ Funcional | 5/5 | Sin sincronización cross-chain |
| `aegis-zk-verifier` | ⚠️ Parcial | 1/1 | No valida revocación, `bytes_to_fr` inseguro |
| `aegis-nullifier` | ✅ Funcional | 1/1 | Desconectado del flujo ZK |
| `aegis-pii-vault` | 🔴 Placeholder | 3/3 | Sin verificación TEE real |
| `aegis-governance` | ⚠️ Parcial | 1/1 | `execute_proposal` TODO, usa `f64` |
| `aegis-rwa` (CW20) | ✅ Funcional | N/A | Compliance no auto-ejecutable |

### 1.2 Auditoría de `aegis-rwa` (Solana/Anchor)

| Componente | Estado | Compila | Deuda Técnica Crítica |
| :--- | :--- | :--- | :--- |
| `compliance-aggregator` | ✅ Funcional | ✅ | Sin lógica de agregación real |
| `compliance-oracle` | ✅ Funcional | ✅ | Lista OFAC hardcodeada |
| `pyth-mock` | ✅ Funcional | ✅ | Solo para testing |
| `reserve-oracle` | ⚠️ Parcial | ✅ | Sin attestation real |
| `identity-verifier` | 🔴 Roto | ❌ (E0432) | `is_registered` compara leaf con root |
| `compliance-hook-refactor` | 🔴 Placeholder | ❌ (E0432) | `is_valid = true` en OFAC |
| `credential-issuer` | 🔴 Bloqueado | ❌ (E0283) | Bug upstream `spl-token-2022` |
| `token-manager` | 🔴 Bloqueado | ❌ (E0283) | Bug upstream `spl-token-2022` |

**Estado global Solana**: 🔴 **50% compilable** (4/8 programas). Bloqueadores upstream documentados.

### 1.3 Auditoría UI/UX (Frontend Next.js)

Basado en la estructura documentada del frontend (`web/` en `aegis-rwa`):

| Área | Estado | Problemas Identificados |
| :--- | :--- | :--- |
| **App Router** | ⚠️ Parcial | Rutas definidas pero con placeholders |
| **Componentes** | ⚠️ 80% UI listo | Sin integración backend completa |
| **Hooks de Anchor** | 🔴 30% funcional | Dependen de programas que no compilan |
| **Manejo de errores** | 🔴 Débil | Sin retry logic ni fallbacks |
| **Loading states** | ⚠️ Básico | Sin skeletons ni optimistic UI |
| **Accesibilidad** | 🔴 No auditada | Sin ARIA labels, contraste no validado |
| **i18n** | ❌ No implementado | Solo español hardcoded |
| **Responsive** | ⚠️ Parcial | Mobile-first no validado |

#### Dead Code y Código Legado Detectado

**En `aegis-rwa` (Solana)**:
- ❌ `main.rs` stubs en `identity-verifier` y `token-manager` (workaround temporal)
- ❌ Comentarios `// TODO` en 12+ ubicaciones críticas
- ❌ Variables hardcodeadas `let is_valid = true;` en flujos de compliance
- ❌ `#![allow(unused_imports)]` como workaround en `identity-verifier`
- ❌ Imports no utilizados en `compliance-aggregator` (aunque limpiado parcialmente)

**En `aegis_cosmos`**:
- ❌ `query_stats` devuelve todo en cero (placeholder)
- ❌ `query_list_pii` devuelve array vacío siempre
- ❌ Stubs vacíos en `execute_register_algorithm`, `execute_deprecate_algorithm`, `execute_retire_algorithm`
- ❌ `algorithm_registry` referenciado pero no implementado
- ❌ `query_subject_from_credential` en `revocation-registry` con fallback a "unknown"

---

## 🗑️ PARTE 2: FUNCIONALIDADES A ELIMINAR O REFACTORIZAR

### 2.1 Eliminaciones Recomendadas (Reducir Complejidad)

| Elemento | Proyecto | Razón | Acción |
| :--- | :--- | :--- | :--- |
| `pyth-mock` | Solana | Solo testing, no aporta valor productivo | 🗑️ Mover a directorio `tests/` |
| Stubs `main.rs` | Solana | Workaround temporal, ensucia el build | 🗑️ Eliminar tras fix de toolchain |
| `algorithm_registry` (stubs) | Cosmos | Promesa no implementada de cripto-agilidad | 🗑️ Eliminar hasta tener plan real |
| `query_stats` (placeholder) | Cosmos | Devuelve datos falsos, engañoso | 🗑️ Eliminar o implementar real |
| `query_list_pii` (placeholder) | Cosmos | Siempre devuelve vacío | 🗑️ Eliminar hasta migrar a Secret Network |
| `#![allow(unused_imports)]` | Solana | Oculta problemas reales | 🗑️ Eliminar tras fix |

### 2.2 Refactorizaciones Recomendadas (Mejorar Complejidad Algorítmica)

| Elemento | Proyecto | Problema | Refactor |
| :--- | :--- | :--- | :--- |
| `check_proposal_status` | Cosmos | Usa `f64` (no determinismo) | 🔄 Reemplazar por aritmética `u128` |
| `bytes_to_fr` | Cosmos | `Fr::new_unchecked` inseguro | 🔄 Usar `from_be_bytes_mod_order` |
| `is_registered` | Solana | Compara leaf con root (lógica rota) | 🔄 Implementar verificación de prueba Merkle real |
| `transfer_hook` | Solana | Validaciones placeholder | 🔄 Implementar CPIs reales |
| `execute_proposal` | Cosmos | TODO completo | 🔄 Implementar ejecución de acciones reales |
| `query_is_revoked` | Cosmos | Duplicado en `credential-issuer` y `revocation-registry` | 🔄 Unificar en un solo contrato |
| `MEMBER_WEIGHTS` | Cosmos | Sin snapshot, vulnerable a flash loans | 🔄 Implementar snapshot en `SubmitProposal` |
| `PENDING_VERIFICATIONS` | Cosmos | Map con clave compuesta compleja | 🔄 Simplificar con `Item` por packet |

### 2.3 Optimizaciones de Complejidad Algorítmica

| Operación | Complejidad Actual | Complejidad Objetivo | Técnica |
| :--- | :--- | :--- | :--- |
| Verificación Merkle Proof | O(n) con iteración | O(log n) | 🚀 Usar iteración con hash acumulativo |
| Búsqueda de credenciales por sujeto | O(n) con iteración | O(1) | 🚀 Índice `Map<Addr, Vec<CredentialId>>` |
| Validación OFAC | O(n) con linear scan | O(1) | 🚀 Bloom filter + Merkle set |
| Query de proposals | O(n) con keys_raw | O(log n) | 🚀 Índice paginado con `Bound` |
| Conteo de revocaciones | O(1) (contador) | ✅ Óptimo | Mantener |
| Verificación ZK | O(1) (Groth16) | ✅ Óptimo | Mantener |

---

## 🎯 PARTE 3: ROADMAP EVOLUTIVO JERÁRQUICO

### Estructura del Roadmap

```
FASE 0: ESTABILIZACIÓN (Semanas 1-2)
   └─ Desbloquear compilación y eliminar deuda crítica

FASE 1: INTEGRIDAD DEL NÚCLEO (Semanas 3-6)
   ├─ 1.1: Correcciones de seguridad críticas
   ├─ 1.2: Lógica de compliance auto-ejecutable
   └─ 1.3: Gobernanza funcional

FASE 2: INTEGRACIÓN CROSS-CHAIN (Semanas 7-10)
   ├─ 2.1: Handlers IBC en Solana
   ├─ 2.2: Sincronización de Merkle Root
   └─ 2.3: Consultas cross-chain

FASE 3: CAPA DE CUSTODIA Y RESERVAS (Semanas 11-14)
   ├─ 3.1: Proof of Reserves real
   ├─ 3.2: Oráculos de precios (Pyth)
   └─ 3.3: Detección de déficit

FASE 4: MERCADO SECUNDARIO (Semanas 15-20)
   ├─ 4.1: AMM con compliance hook
   ├─ 4.2: Redemption queue
   └─ 4.3: Price discovery

FASE 5: PRIVACIDAD AVANZADA (Semanas 21-26)
   ├─ 5.1: ZK proofs integrados en transfers
   ├─ 5.2: TEE real (Secret Network)
   └─ 5.3: Selective disclosure

FASE 6: UI/UX Y OBSERVABILIDAD (Semanas 27-30)
   ├─ 6.1: Frontend completo con integración real
   ├─ 6.2: Dashboards de monitoreo
   └─ 6.3: Documentación pública
```

---

## 🔧 FASE 0: ESTABILIZACIÓN (Semanas 1-2)

### 🎯 Objetivo
Desbloquear la compilación del 100% del workspace Solana y eliminar deuda técnica crítica en Cosmos.

### 📋 Tareas

#### 0.1 - Downgrade de Toolchain en Solana
**Proyecto**: `aegis-rwa`
**Criterios de Aceptación**:
- [ ] `rust-toolchain.toml` apunta a `1.81.0` (stable) o versión recomendada por Anchor
- [ ] `cargo build --workspace --release` compila los 8 programas sin errores
- [ ] `cargo clippy --workspace -- -D warnings` pasa con 0 warnings
- [ ] Eliminar todos los `#![allow(unused_imports)]` workarounds
- [ ] Eliminar stubs `main.rs` innecesarios
- [ ] CI/CD de GitHub Actions ejecuta build en verde

**Instrucciones explícitas**:
```bash
# 1. Actualizar rust-toolchain.toml
echo '[toolchain]
channel = "1.81.0"
components = ["rustfmt", "clippy"]' > solana-rwa/rust-toolchain.toml

# 2. Verificar compatibilidad con anchor-lang 0.30.x
# 3. Ejecutar cargo update para resolver dependencias
# 4. Corregir errores de compilación uno por uno
```

#### 0.2 - Limpieza de Placeholders en Cosmos
**Proyecto**: `aegis_cosmos`
**Criterios de Aceptación**:
- [ ] Eliminar `query_stats` placeholder o implementar con contadores reales
- [ ] Eliminar `query_list_pii` placeholder hasta migración a Secret Network
- [ ] Documentar en `KNOWN_ISSUES.md` los stubs de `algorithm_registry`
- [ ] Todos los tests unitarios siguen pasando (22/22)

**Instrucciones explícitas**:
- Crear archivo `docs/PLACEHOLDERS.md` listando cada placeholder con:
  - Ubicación exacta (archivo + línea)
  - Razón del placeholder
  - Plan de resolución
  - Fecha objetivo

#### 0.3 - Documentación de Bloqueadores Upstream
**Proyecto**: `aegis-rwa`
**Criterios de Aceptación**:
- [ ] Archivo `KNOWN_ISSUES.md` creado con formato estándar
- [ ] Error E0283 documentado con causa raíz y workaround
- [ ] Error E0432 documentado con causa raíz y workaround
- [ ] Plan de monitoreo de releases de `solana-program-library`
- [ ] Frontend puede avanzar independientemente

#### 0.4 - Auditoría UI/UX Inicial
**Proyecto**: `aegis-rwa` (web)
**Criterios de Aceptación**:
- [ ] Inventario completo de componentes y páginas
- [ ] Lista de dead code identificada y marcada para eliminación
- [ ] Mapa de flujos de usuario documentado
- [ ] Lista de placeholders en hooks de Anchor
- [ ] Plan de mocking para desarrollo frontend paralelo

**Instrucciones explícitas**:
```bash
# Generar inventario de componentes
find web/src/components -name "*.tsx" | wc -l
find web/src/hooks -name "*.ts" | wc -l
find web/src/app -name "page.tsx" | wc -l

# Identificar TODOs y FIXMEs
grep -r "TODO\|FIXME\|XXX" web/src/ > ui_debt.txt
```

---

## 🏛️ FASE 1: INTEGRIDAD DEL NÚCLEO (Semanas 3-6)

### 🎯 Objetivo
Corregir vulnerabilidades críticas de seguridad y hacer que la lógica de compliance sea auto-ejecutable.

### 📋 Sub-fase 1.1: Correcciones de Seguridad Críticas (Semanas 3-4)

#### 1.1.1 - Corregir `bytes_to_fr` en `aegis-zk-verifier`
**Proyecto**: `aegis_cosmos`
**Archivo**: `contracts/cosmos/aegis-zk-verifier/src/contract.rs`

**Criterios de Aceptación**:
- [ ] Reemplazar `Fr::new_unchecked` por conversión segura
- [ ] Validar que el valor esté dentro del módulo del campo BN254
- [ ] Tests unitarios cubren casos de borde (valor = módulo, valor > módulo, valor = 0)
- [ ] Benchmark de performance no degrada más del 5%

**Instrucciones explícitas**:
```rust
// ANTES (inseguro):
pub fn bytes_to_fr(bytes: &[u8]) -> Option<Fr> {
    // ... padding ...
    Some(Fr::new_unchecked(ark_ff::BigInt::new(limbs)))
}

// DESPUÉS (seguro):
pub fn bytes_to_fr(bytes: &[u8]) -> Option<Fr> {
    if bytes.len() > 32 {
        return None;
    }
    let mut padded = [0u8; 32];
    padded[32 - bytes.len()..].copy_from_slice(bytes);
    // Usar from_be_bytes_mod_order para reducción modular segura
    Some(Fr::from_be_bytes_mod_order(&padded))
}
```

**Tests requeridos**:
```rust
#[test]
fn test_bytes_to_fr_at_field_modulus() {
    // BN254 modulus: 21888242871839275222246405745257275088548364400416034343698204186575808495617
    let modulus_bytes = /* ... */;
    let result = bytes_to_fr(&modulus_bytes);
    assert_eq!(result, Some(Fr::from(0u64))); // Debe reducir a 0
}
```

#### 1.1.2 - Corregir aritmética `f64` en `aegis-governance`
**Proyecto**: `aegis_cosmos`
**Archivo**: `contracts/cosmos/aegis-governance/src/contract.rs`

**Criterios de Aceptación**:
- [ ] Reemplazar toda aritmética `f64` por `u128`
- [ ] Fórmula: `yes_votes * 100 >= total_votes * threshold_percent`
- [ ] Tests unitarios cubren casos de precisión (ej. 33.33%)
- [ ] Sin pérdida de precisión en ningún caso de borde

**Instrucciones explícitas**:
```rust
// ANTES (peligroso):
let yes_percentage = (proposal.yes_votes.u128() as f64 / total_votes as f64) * 100.0;
if yes_percentage >= threshold_numeric { ... }

// DESPUÉS (seguro):
let threshold_met = proposal.yes_votes.u128() * 100 
    >= total_votes * (threshold_percent as u128);
if threshold_met { ... }
```

#### 1.1.3 - Implementar snapshot de voting power
**Proyecto**: `aegis_cosmos`
**Archivo**: `contracts/cosmos/aegis-governance/src/contract.rs`

**Criterios de Aceptación**:
- [ ] Nuevo estado `PROPOSAL_SNAPSHOTS: Map<u64, Map<Addr, Uint128>>`
- [ ] En `SubmitProposal`, capturar snapshot de `MEMBER_WEIGHTS`
- [ ] En `Vote`, usar snapshot en lugar de `MEMBER_WEIGHTS` actual
- [ ] Test que demuestre que flash loan no afecta votación
- [ ] Query `GetVotingPowerAt(proposal_id, address)` implementado

**Instrucciones explícitas**:
```rust
// Nuevo estado
pub const PROPOSAL_SNAPSHOTS: Map<(u64, &Addr), Uint128> = Map::new("snap");

// En execute_submit_proposal:
for (addr, weight) in MEMBER_WEIGHTS.range(...) {
    PROPOSAL_SNAPSHOTS.save(deps.storage, (proposal_id, &addr), &weight)?;
}

// En execute_vote:
let weight = PROPOSAL_SNAPSHOTS
    .load(deps.storage, (proposal_id, &info.sender))
    .unwrap_or(Uint128::zero());
```

#### 1.1.4 - Corregir `is_registered` en `identity-verifier`
**Proyecto**: `aegis-rwa`
**Archivo**: `solana-rwa/programs/identity-verifier/src/lib.rs`

**Criterios de Aceptación**:
- [ ] Eliminar comparación leaf == root
- [ ] Implementar verificación de prueba Merkle completa
- [ ] Aceptar `proof: Vec<[u8; 32]>`, `leaf: [u8; 32]`, `index: u64`
- [ ] Reconstruir root y comparar con stored root
- [ ] Tests unitarios con árboles de profundidad 1, 5, 10, 20

**Instrucciones explícitas**:
```rust
// ANTES (roto):
pub fn is_registered(ctx: Context<IsRegistered>, wallet: [u8; 32]) -> Result<bool> {
    Ok(wallet == merkle_root.root) // ❌ Incorrecto
}

// DESPUÉS (correcto):
pub fn verify_proof(
    ctx: Context<VerifyProof>,
    proof: Vec<[u8; 32]>,
    leaf: [u8; 32],
    index: u64,
) -> Result<bool> {
    let computed_root = compute_merkle_root(&leaf, &proof, index)?;
    Ok(computed_root == ctx.accounts.merkle_root.root)
}

fn compute_merkle_root(
    leaf: &[u8; 32],
    proof: &[[u8; 32]],
    mut index: u64,
) -> Result<[u8; 32]> {
    let mut current = *leaf;
    for sibling in proof {
        current = if index % 2 == 0 {
            hash_pair(&current, sibling)
        } else {
            hash_pair(sibling, &current)
        };
        index /= 2;
    }
    Ok(current)
}
```

### 📋 Sub-fase 1.2: Compliance Auto-Ejecutable (Semanas 4-5)

#### 1.2.1 - Conectar `aegis-zk-verifier` con `revocation-registry`
**Proyecto**: `aegis_cosmos`

**Criterios de Aceptación**:
- [ ] `execute_verify_proof` consulta `revocation-registry` antes de validar
- [ ] Si credencial está revocada, retornar error `CredentialRevoked`
- [ ] Nuevo parámetro en `VerifyProof { credential_id, ... }`
- [ ] Tests de integración: credencial activa pasa, revocada falla
- [ ] Query `IsCredentialValid(credential_id)` expuesto

**Instrucciones explícitas**:
```rust
// En execute_verify_proof, ANTES de verificar la prueba:
let is_revoked: bool = deps.querier.query_wasm_smart(
    revocation_registry_addr,
    &RevocationQueryMsg::IsRevoked { credential_id: credential_id.clone() }
)?;

if is_revoked {
    return Err(ContractError::CredentialRevoked(credential_id));
}

// Luego proceder con verificación ZK
```

#### 1.2.2 - Implementar `before_transfer` hook en `aegis-rwa` (Cosmos)
**Proyecto**: `aegis_cosmos`
**Archivo**: `contracts/cosmos/aegis-rwa/src/contract.rs`

**Criterios de Aceptación**:
- [ ] En `execute_transfer`, validar `compliance_expiry` del sender
- [ ] Si `current_time > compliance_expiry`, retornar error `ComplianceExpired`
- [ ] Validar que cuenta no esté congelada
- [ ] Tests: transferencia con KYC vigente pasa, con KYC expirado falla
- [ ] Tests: transferencia desde cuenta congelada falla

**Instrucciones explícitas**:
```rust
fn execute_transfer(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    recipient: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    let sender_account = ACCOUNTS.load(deps.storage, &info.sender)?;
    
    // Validación 1: Cuenta no congelada
    if sender_account.frozen {
        return Err(ContractError::AccountFrozen);
    }
    
    // Validación 2: Compliance vigente
    if let Some(expiry) = sender_account.compliance_expiry {
        if env.block.time.seconds() > expiry {
            return Err(ContractError::ComplianceExpired {
                expired_at: expiry,
                current: env.block.time.seconds(),
            });
        }
    }
    
    // Validación 3: Balance suficiente
    if sender_account.balance < amount {
        return Err(ContractError::InsufficientBalance);
    }
    
    // Ejecutar transferencia
    // ...
}
```

#### 1.2.3 - Implementar CPIs reales en `compliance-hook` (Solana)
**Proyecto**: `aegis-rwa`
**Archivo**: `solana-rwa/programs/compliance-hook-refactor/src/lib.rs`

**Criterios de Aceptación**:
- [ ] Eliminar `let identity_valid = sender_identity.data_len() > 0;`
- [ ] Implementar CPI a `identity-verifier::verify_proof`
- [ ] Eliminar `let is_valid = true;` en OFAC check
- [ ] Implementar CPI a `compliance-oracle::check_sanctions`
- [ ] Tests: transferencia con proof válido pasa
- [ ] Tests: transferencia con proof inválido falla
- [ ] Tests: transferencia a wallet sancionada falla

**Instrucciones explícitas**:
```rust
// Reemplazar placeholder de KYC:
let identity_valid = invoke_verify_proof_cpi(
    &ctx.accounts.identity_verifier_program,
    &ctx.accounts.sender_identity,
    &ctx.accounts.merkle_root,
    &proof_data,
)?;

// Reemplazar placeholder de OFAC:
let ofac_valid = invoke_check_sanctions_cpi(
    &ctx.accounts.compliance_oracle_program,
    &ctx.accounts.oracle_account,
    &sender.key(),
)?;
```

#### 1.2.4 - Implementar `execute_proposal` real en gobernanza
**Proyecto**: `aegis_cosmos`
**Archivo**: `contracts/cosmos/aegis-governance/src/contract.rs`

**Criterios de Aceptación**:
- [ ] Definir estructura `ProposalAction` con tipos:
  - `UpdateContractConfig { contract_addr, msg }`
  - `TransferFunds { to, amount }`
  - `UpgradeContract { contract_addr, new_code_id }`
  - `UpdateParameter { param_name, new_value }`
- [ ] En `execute_proposal`, iterar sobre `actions` y ejecutar cada una
- [ ] Validar que el contrato de gobernanza tenga permisos sobre los contratos target
- [ ] Tests: propuesta con acción `UpdateParameter` se ejecuta correctamente
- [ ] Tests: propuesta con acción no autorizada falla

**Instrucciones explícitas**:
```rust
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ProposalAction {
    UpdateContractConfig {
        contract_addr: String,
        msg: Binary,
    },
    TransferFunds {
        to: String,
        amount: Vec<Coin>,
    },
    UpgradeContract {
        contract_addr: String,
        new_code_id: u64,
    },
}

fn execute_proposal(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    proposal_id: u64,
) -> Result<Response, ContractError> {
    let mut proposal = PROPOSALS.load(deps.storage, proposal_id)?;
    
    // Validar timelock
    // ...
    
    // Ejecutar acciones
    let mut response = Response::new();
    for action in proposal.actions {
        match action {
            ProposalAction::UpdateContractConfig { contract_addr, msg } => {
                response = response.add_message(WasmMsg::Execute {
                    contract_addr,
                    msg,
                    funds: vec![],
                });
            }
            ProposalAction::TransferFunds { to, amount } => {
                response = response.add_message(BankMsg::Send {
                    to_address: to,
                    amount,
                });
            }
            // ... otros casos
        }
    }
    
    proposal.status = ProposalStatus::Executed;
    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;
    
    Ok(response)
}
```

### 📋 Sub-fase 1.3: Gobernanza Robusta (Semanas 5-6)

#### 1.3.1 - Implementar Risk Committee Multisig
**Proyecto**: `aegis_cosmos`

**Criterios de Aceptación**:
- [ ] Nuevo contrato `risk-committee` con multisig 2/3 o 3/5
- [ ] Permisos especiales para:
  - Emergency pause de cualquier contrato
  - Veto de propuestas en timelock
  - Actualización de oráculos
- [ ] Rotación de miembros vía gobernanza
- [ ] Tests: veto de propuesta maliciosa funciona
- [ ] Tests: emergency pause bloquea transfers

#### 1.3.2 - Implementar Timelock Real
**Proyecto**: `aegis_cosmos`

**Criterios de Aceptación**:
- [ ] Todas las propuestas aprobadas entran en timelock de 48h
- [ ] Durante timelock, cualquier usuario puede ver la acción pendiente
- [ ] Risk committee puede vetar durante timelock
- [ ] Después de timelock, cualquiera puede ejecutar
- [ ] Tests: ejecución antes de timelock falla
- [ ] Tests: ejecución después de timelock pasa

---

## 🔗 FASE 2: INTEGRACIÓN CROSS-CHAIN (Semanas 7-10)

### 🎯 Objetivo
Implementar sincronización trust-minimized entre Cosmos y Solana vía IBC.

### 📋 Sub-fase 2.1: Handlers IBC en Solana (Semanas 7-8)

#### 2.1.1 - Crear programa IBC Receiver en Solana
**Proyecto**: `aegis-rwa`

**Criterios de Aceptación**:
- [ ] Nuevo programa `aegis-ibc-receiver` con Anchor
- [ ] Handler para paquetes `MerkleRootUpdate`
- [ ] Handler para paquetes `ComplianceQuery`
- [ ] Verificación de firma del relayer autorizado
- [ ] Prevención de replay con nonce
- [ ] Tests con paquetes simulados

**Instrucciones explícitas**:
```rust
// solana-rwa/programs/aegis-ibc-receiver/src/lib.rs
#[program]
pub mod aegis_ibc_receiver {
    use super::*;
    
    pub fn receive_merkle_root_update(
        ctx: Context<ReceiveMerkleRootUpdate>,
        new_root: [u8; 32],
        timestamp: i64,
        relayer_sig: [u8; 64],
        nonce: u64,
    ) -> Result<()> {
        // 1. Verificar firma del relayer
        verify_relayer_signature(&relayer_sig, &new_root, timestamp, nonce)?;
        
        // 2. Verificar nonce (replay protection)
        require!(nonce > ctx.accounts.state.last_nonce, ErrorCode::ReplayAttack);
        
        // 3. Verificar timestamp (no stale)
        let clock = Clock::get()?;
        require!(
            timestamp > clock.unix_timestamp - 3600,
            ErrorCode::StalePacket
        );
        
        // 4. Actualizar merkle root en identity-verifier vía CPI
        invoke_update_root_cpi(
            &ctx.accounts.identity_verifier_program,
            new_root,
        )?;
        
        // 5. Actualizar estado local
        ctx.accounts.state.last_nonce = nonce;
        ctx.accounts.state.last_root_update = timestamp;
        
        Ok(())
    }
}
```

#### 2.1.2 - Definir esquema Protobuf de paquetes IBC
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Archivo `proto/aegis/packets.proto` con definiciones:
  - `MerkleRootUpdatePacket`
  - `ComplianceQueryPacket`
  - `ComplianceResponsePacket`
  - `ReserveAttestationPacket`
- [ ] Generación de código Rust desde proto
- [ ] Tests de serialización/deserialización
- [ ] Documentación de cada campo

**Instrucciones explícitas**:
```protobuf
// proto/aegis/packets.proto
syntax = "proto3";
package aegis.packets;

message MerkleRootUpdatePacket {
    bytes new_root = 1;           // 32 bytes
    int64 timestamp = 2;          // Unix timestamp
    uint64 nonce = 3;             // Replay protection
    bytes relayer_signature = 4;  // Ed25519 signature
    string source_chain = 5;      // "cosmos" o "solana"
}

message ComplianceQueryPacket {
    string query_id = 1;
    bytes wallet_address = 2;     // 32 bytes
    QueryType query_type = 3;
}

enum QueryType {
    QUERY_TYPE_UNSPECIFIED = 0;
    QUERY_TYPE_OFAC_CHECK = 1;
    QUERY_TYPE_CREDENTIAL_VALID = 2;
    QUERY_TYPE_JURISDICTION = 3;
}
```

### 📋 Sub-fase 2.2: Sincronización de Merkle Root (Semanas 8-9)

#### 2.2.1 - Implementar emisor IBC en Cosmos
**Proyecto**: `aegis_cosmos`

**Criterios de Aceptación**:
- [ ] En `merkle-anchor.UpdateRoot`, emitir paquete IBC automáticamente
- [ ] Paquete contiene: new_root, timestamp, nonce
- [ ] Relayer autorizado firma el paquete
- [ ] Estado `PENDING_ROOT_UPDATES` tracking de paquetes enviados
- [ ] Handler `ibc_packet_ack` actualiza estado
- [ ] Handler `ibc_packet_timeout` reintenta o notifica

**Instrucciones explícitas**:
```rust
// En merkle-anchor, execute_update_root:
fn execute_update_root(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    new_root: [u8; 32],
) -> Result<Response, ContractError> {
    // ... actualizar root local ...
    
    // Construir paquete IBC
    let packet = MerkleRootUpdatePacket {
        new_root,
        timestamp: env.block.time.seconds() as i64,
        nonce: NEXT_NONCE.load(deps.storage)?,
        relayer_signature: vec![], // Firmado por relayer off-chain
        source_chain: "cosmos".to_string(),
    };
    
    NEXT_NONCE.save(deps.storage, &(packet.nonce + 1))?;
    
    // Enviar vía IBC
    let ibc_msg = IbcMsg::SendPacket {
        channel_id: SOLANA_CHANNEL_ID.to_string(),
        data: to_json_binary(&packet)?,
        timeout: IbcTimeout::with_timestamp(
            env.block.time.plus_seconds(3600)
        ),
    };
    
    PENDING_ROOT_UPDATES.save(deps.storage, packet.nonce, &packet)?;
    
    Ok(Response::new().add_message(ibc_msg))
}
```

#### 2.2.2 - Implementar relayer autorizado
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Clave Ed25519 del relayer registrada en gobernanza de Cosmos
- [ ] Clave pública registrada en `aegis-ibc-receiver` de Solana
- [ ] Rotación de clave vía propuesta de gobernanza
- [ ] Monitoreo de actividad del relayer
- [ ] Fallback a multisig si relayer falla

### 📋 Sub-fase 2.3: Consultas Cross-Chain (Semanas 9-10)

#### 2.3.1 - Implementar flujo de Compliance Query
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] `compliance-hook` en Solana puede enviar query a Cosmos
- [ ] Cosmos responde con estado de credencial
- [ ] Timeout de 30 segundos con fallback a lista local
- [ ] Cache de respuestas en Solana (TTL 5 min)
- [ ] Tests E2E: transfer bloqueada por credencial revocada en Cosmos

**Instrucciones explícitas**:
```rust
// En compliance-hook de Solana:
fn check_credential_cross_chain(
    ctx: &Context<TransferHook>,
    wallet: &Pubkey,
) -> Result<bool> {
    // 1. Verificar cache local
    if let Some(cached) = ctx.accounts.compliance_cache.get(wallet) {
        if cached.timestamp > Clock::get()?.unix_timestamp - 300 {
            return Ok(cached.is_valid);
        }
    }
    
    // 2. Enviar query IBC a Cosmos
    let query_packet = ComplianceQueryPacket {
        query_id: generate_query_id(),
        wallet_address: wallet.to_bytes(),
        query_type: QueryType::CredentialValid,
    };
    
    // 3. Esperar ACK con timeout
    // ...
    
    // 4. Actualizar cache
    // ...
}
```

---

## 🏦 FASE 3: CAPA DE CUSTODIA Y RESERVAS (Semanas 11-14)

### 🎯 Objetivo
Implementar Proof of Reserves real y oráculos de precios.

### 📋 Sub-fase 3.1: Proof of Reserves Real (Semanas 11-12)

#### 3.1.1 - Implementar `custodian-registry`
**Proyecto**: `aegis_cosmos`

**Criterios de Aceptación**:
- [ ] Nuevo contrato `custodian-registry`
- [ ] Registro de custodios aprobados con:
  - Nombre, jurisdicción, licencia
  - Clave pública para attestations
  - Límite de exposición
- [ ] Gobernanza aprueba/remueve custodios
- [ ] Tests: solo custodios aprobados pueden attestar

#### 3.1.2 - Implementar `reserve-oracle` real en Cosmos
**Proyecto**: `aegis_cosmos`

**Criterios de Aceptación**:
- [ ] Custodios firman attestations off-chain
- [ ] Oráculo verifica firma y actualiza reservas
- [ ] Contrato RWA compara supply vs reservas
- [ ] Si supply > reservas: modo déficit activado
- [ ] Alerta automática a gobernanza
- [ ] Tests: déficit detectado bloquea nuevos mints

**Instrucciones explícitas**:
```rust
#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::SubmitAttestation {
            custodian_id,
            reserves_amount,
            timestamp,
            signature,
        } => {
            // 1. Verificar custodio aprobado
            let custodian = CUSTODIANS.load(deps.storage, &custodian_id)?;
            
            // 2. Verificar firma
            verify_attestation_signature(
                &custodian.public_key,
                reserves_amount,
                timestamp,
                &signature,
            )?;
            
            // 3. Actualizar reservas
            RESERVES.save(deps.storage, &custodian_id, &ReserveEntry {
                amount: reserves_amount,
                timestamp,
                attested_by: custodian_id.clone(),
            })?;
            
            // 4. Verificar 1:1 backing
            let total_reserves = calculate_total_reserves(deps.as_ref())?;
            let total_supply = get_total_supply(deps.as_ref())?;
            
            if total_supply > total_reserves {
                // Activar modo déficit
                DEFICIT_MODE.save(deps.storage, &true)?;
                
                // Notificar gobernanza
                emit_deficit_alert(deps, env, total_supply, total_reserves)?;
            }
            
            Ok(Response::new())
        }
        // ...
    }
}
```

#### 3.1.3 - Implementar `reserve-oracle` real en Solana
**Proyecto**: `aegis-rwa`

**Criterios de Aceptación**:
- [ ] Refactorizar `reserve-oracle` para aceptar attestations reales
- [ ] Verificación de firmas de custodios
- [ ] Integración con `solana-rwa` para bloquear mints en déficit
- [ ] Tests: mint bloqueado si supply > reservas

### 📋 Sub-fase 3.2: Oráculos de Precios Pyth (Semanas 12-13)

#### 3.2.1 - Integrar Pyth Network en Cosmos
**Proyecto**: `aegis_cosmos`

**Criterios de Aceptación**:
- [ ] Contrato `pyth-oracle` que lee feeds de Pyth
- [ ] Soporte para múltiples price feeds (RWA tokens)
- [ ] Validación de staleness (no datos > 1h viejos)
- [ ] Validación de confidence interval
- [ ] Tests: precio válido aceptado, precio stale rechazado

#### 3.2.2 - Integrar Pyth Network en Solana
**Proyecto**: `aegis-rwa`

**Criterios de Aceptación**:
- [ ] Reemplazar `pyth-mock` con Pyth real
- [ ] Leer price feeds oficiales de Pyth
- [ ] Validación de staleness y confidence
- [ ] Tests E2E con price feed real (devnet)

### 📋 Sub-fase 3.3: Detección de Déficit (Semana 14)

#### 3.3.1 - Implementar Insurance Fund
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Contrato `insurance-fund` con reservas
- [ ] Funding vía fees de transacción (0.1%)
- [ ] Gobernanza decide uso de fondos
- [ ] Tests: fondo cubre déficit pequeño
- [ ] Tests: déficit grande requiere recapitalización

---

## 💹 FASE 4: MERCADO SECUNDARIO (Semanas 15-20)

### 🎯 Objetivo
Implementar liquidez para RWA tokens.

### 📋 Sub-fase 4.1: AMM con Compliance Hook (Semanas 15-17)

#### 4.1.1 - Diseñar AMM con restricciones de compliance
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Pool de liquidez solo accesible para wallets KYC
- [ ] Hook de compliance en cada swap
- [ ] Límites de slippage configurables
- [ ] Fees distribuidos a LPs y protocolo
- [ ] Tests: swap sin KYC bloqueado
- [ ] Tests: swap con KYC pasa

**Instrucciones explícitas**:
```rust
// AMM con compliance check
fn execute_swap(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    token_in: String,
    token_out: String,
    amount_in: Uint128,
    min_amount_out: Uint128,
) -> Result<Response, ContractError> {
    // 1. Verificar KYC del usuario
    verify_kyc(deps.as_ref(), &info.sender)?;
    
    // 2. Verificar tokens son RWA aprobados
    verify_rwa_token(deps.as_ref(), &token_in)?;
    verify_rwa_token(deps.as_ref(), &token_out)?;
    
    // 3. Calcular swap con fórmula constant product
    let amount_out = calculate_swap(amount_in, pool_state)?;
    
    // 4. Validar slippage
    require!(amount_out >= min_amount_out, ContractError::SlippageExceeded);
    
    // 5. Ejecutar swap
    // ...
}
```

#### 4.1.2 - Implementar Redemption Queue
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Cola FIFO de redenciones
- [ ] Settlement T+N configurable
- [ ] Pro-rata si hay límite diario
- [ ] Cancelación por usuario antes de settlement
- [ ] Tests: redención procesada en orden
- [ ] Tests: pro-rata funciona correctamente

### 📋 Sub-fase 4.2: Price Discovery (Semanas 18-19)

#### 4.2.1 - Implementar TWAP Oracle
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Cálculo de Time-Weighted Average Price
- [ ] Ventanas de 1h, 24h, 7d
- [ ] Resistente a manipulación
- [ ] Tests: TWAP correcto con datos sintéticos

### 📋 Sub-fase 4.3: Settlement Engine (Semana 20)

#### 4.3.1 - Implementar Settlement Atómico
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Atomic swap token ↔ stablecoin
- [ ] Reversión automática si falla una pata
- [ ] Soporte para settlement T+0 y T+N
- [ ] Tests: settlement atómico funciona
- [ ] Tests: reversión funciona correctamente

---

## 🔐 FASE 5: PRIVACIDAD AVANZADA (Semanas 21-26)

### 🎯 Objetivo
Implementar privacidad real con ZK y TEE.

### 📋 Sub-fase 5.1: ZK Proofs en Transfers (Semanas 21-23)

#### 5.1.1 - Integrar ZK proofs en flujo de transferencia
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Usuario puede generar ZK proof de:
  - "Mi credencial es válida"
  - "No estoy en OFAC"
  - "Mi balance ≥ monto"
- [ ] Transfer acepta proof en lugar de datos plaintext
- [ ] Nullifier registrado para prevenir replay
- [ ] Tests: proof válido pasa
- [ ] Tests: proof inválido falla
- [ ] Tests: nullifier repetido falla

#### 5.1.2 - Implementar Selective Disclosure
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Usuario puede revelar solo:
  - Jurisdicción (sin identidad)
  - Edad mínima (sin fecha exacta)
  - Balance mínimo (sin monto exacto)
- [ ] Circuitos ZK específicos para cada claim
- [ ] Tests: disclosure parcial funciona

### 📋 Sub-fase 5.2: TEE Real (Semanas 23-25)

#### 5.2.1 - Migrar `aegis-pii-vault` a Secret Network
**Proyecto**: `aegis_cosmos`

**Criterios de Aceptación**:
- [ ] Contrato reescrito como SNIP-20/21
- [ ] Cifrado automático de datos en reposo
- [ ] Queries cifradas end-to-end
- [ ] Verificación de atestación TEE real
- [ ] Tests: datos cifrados no son legibles on-chain
- [ ] Tests: solo usuario autorizado puede descifrar

### 📋 Sub-fase 5.3: Balance Threshold Proofs (Semana 26)

#### 5.3.1 - Implementar circuitos de balance
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Circuitos ZK para probar balance ≥ threshold
- [ ] Sin revelar monto exacto
- [ ] Integración con transfer hook
- [ ] Tests: proof correcto para balance suficiente
- [ ] Tests: proof falla para balance insuficiente

---

## 🎨 FASE 6: UI/UX Y OBSERVABILIDAD (Semanas 27-30)

### 🎯 Objetivo
Frontend completo, accesible y con monitoreo.

### 📋 Sub-fase 6.1: Frontend Completo (Semanas 27-28)

#### 6.1.1 - Refactor de componentes existentes
**Proyecto**: `aegis-rwa` (web)

**Criterios de Aceptación**:
- [ ] Eliminar dead code identificado en auditoría
- [ ] Reemplazar placeholders por integraciones reales
- [ ] Implementar skeletons para loading states
- [ ] Implementar optimistic UI para transfers
- [ ] Error boundaries en todas las rutas
- [ ] Toast notifications con retry logic

**Instrucciones explícitas**:
```tsx
// Skeleton component
export const TransferSkeleton = () => (
  <div className="animate-pulse space-y-4">
    <div className="h-10 bg-gray-200 rounded" />
    <div className="h-10 bg-gray-200 rounded" />
    <div className="h-12 bg-gray-200 rounded" />
  </div>
);

// Error boundary
export class TransferErrorBoundary extends React.Component {
  state = { hasError: false, error: null };
  
  static getDerivedStateFromError(error) {
    return { hasError: true, error };
  }
  
  render() {
    if (this.state.hasError) {
      return <TransferErrorFallback 
        error={this.state.error}
        onRetry={() => this.setState({ hasError: false })}
      />;
    }
    return this.props.children;
  }
}
```

#### 6.1.2 - Implementar i18n
**Proyecto**: `aegis-rwa` (web)

**Criterios de Aceptación**:
- [ ] Soporte para español e inglés mínimo
- [ ] Sistema de traducciones con next-intl
- [ ] Detección automática de locale
- [ ] Selector manual de idioma
- [ ] Todas las strings traducidas

#### 6.1.3 - Auditoría de accesibilidad
**Proyecto**: `aegis-rwa` (web)

**Criterios de Aceptación**:
- [ ] ARIA labels en todos los inputs
- [ ] Navegación completa por teclado
- [ ] Contraste WCAG AA en todos los textos
- [ ] Screen reader testing con NVDA/VoiceOver
- [ ] Focus indicators visibles
- [ ] Tests automatizados con axe-core

### 📋 Sub-fase 6.2: Dashboards de Monitoreo (Semanas 28-29)

#### 6.2.1 - Implementar métricas Prometheus
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] Métricas expuestas:
  - `aegis_transfers_total{status="success|failed"}`
  - `aegis_zk_verification_duration_seconds`
  - `aegis_ibc_packets_total{status="acked|timeout"}`
  - `aegis_compliance_checks_total{result="pass|fail"}`
  - `aegis_reserve_deficit_detected`
- [ ] Endpoint `/metrics` en cada contrato
- [ ] Tests: métricas se actualizan correctamente

#### 6.2.2 - Grafana Dashboards
**Proyecto**: Infraestructura

**Criterios de Aceptación**:
- [ ] Dashboard de compliance en tiempo real
- [ ] Dashboard de reservas con alertas
- [ ] Dashboard de IBC con latencias
- [ ] Alertas configuradas:
  - HighRevocationRate
  - ZKVerificationFailureRate
  - IBCTimeoutSpiking
  - ReserveDeficitDetected

### 📋 Sub-fase 6.3: Documentación Pública (Semana 30)

#### 6.3.1 - Documentación técnica
**Proyecto**: Ambos

**Criterios de Aceptación**:
- [ ] README principal con arquitectura
- [ ] ADRs para cada decisión importante
- [ ] Especificación de contratos (API docs)
- [ ] Guías de deployment
- [ ] Threat model documentado
- [ ] Runbooks para incidentes

#### 6.3.2 - Documentación de usuario
**Proyecto**: `aegis-rwa` (web)

**Criterios de Aceptación**:
- [ ] Guía de onboarding KYC
- [ ] FAQ de compliance
- [ ] Tutoriales de transferencia
- [ ] Videos explicativos
- [ ] Soporte in-app con chat

---

## 📋 RESUMEN DE INSTRUCCIONES POR PROYECTO

### Para `aegis_cosmos`:

```
PRIORIDAD INMEDIATA (Fase 0-1):
1. Limpiar placeholders (query_stats, query_list_pii)
2. Corregir bytes_to_fr con from_be_bytes_mod_order
3. Reemplazar f64 por u128 en gobernanza
4. Implementar snapshot de voting power
5. Conectar zk-verifier con revocation-registry
6. Implementar before_transfer hook en aegis-rwa
7. Implementar execute_proposal real

PRIORIDAD MEDIA (Fase 2-3):
8. Implementar emisor IBC en merkle-anchor
9. Crear custodian-registry
10. Implementar reserve-oracle real
11. Integrar Pyth Network

PRIORIDAD BAJA (Fase 4-6):
12. AMM con compliance
13. ZK proofs integrados
14. Migrar pii-vault a Secret Network
```

### Para `aegis-rwa`:

```
PRIORIDAD INMEDIATA (Fase 0-1):
1. Downgrade toolchain a Rust 1.81.0 stable
2. Eliminar stubs main.rs y allow workarounds
3. Corregir is_registered en identity-verifier
4. Implementar CPIs reales en compliance-hook
5. Reemplazar placeholders de OFAC y KYC

PRIORIDAD MEDIA (Fase 2-3):
6. Crear programa aegis-ibc-receiver
7. Implementar handlers IBC
8. Refactorizar reserve-oracle para attestations reales
9. Integrar Pyth Network real

PRIORIDAD BAJA (Fase 4-6):
10. AMM con compliance hook
11. Redemption queue
12. ZK proofs en transfers
```

### Para UI/UX (Frontend):

```
PRIORIDAD INMEDIATA (Fase 0):
1. Auditoría de dead code
2. Inventario de placeholders
3. Plan de mocking para desarrollo paralelo

PRIORIDAD MEDIA (Fase 6):
4. Refactor de componentes
5. Implementar skeletons y optimistic UI
6. i18n (español/inglés)
7. Auditoría de accesibilidad
8. Error boundaries y retry logic

PRIORIDAD BAJA:
9. Dashboards de usuario
10. Documentación y tutoriales
```

---

## 🎯 CRITERIOS DE DEFINICIÓN DE "HECHO" (DoD) GLOBAL

Para que cualquier tarea se considere completada debe cumplir:

1. **Código**: Compila sin warnings, pasa `cargo clippy -- -D warnings`
2. **Tests**: Cobertura >85% en lógica crítica, todos los tests pasan
3. **Documentación**: Docstrings en todas las funciones públicas
4. **Seguridad**: Sin vulnerabilidades conocidas (auditado por pares)
5. **Integración**: Tests E2E con otros contratos afectados
6. **UI/UX**: Si aplica, accesible, responsive, con loading states
7. **Observabilidad**: Métricas y logs adecuados
8. **Review**: Aprobado por al menos 2 reviewers

---

## 📊 MÉTRICAS DE ÉXITO DEL ROADMAP

| KPI | Objetivo | Medición |
| :--- | :--- | :--- |
| % compilación Solana | 100% | `cargo build --workspace` |
| % cobertura de tests | >85% | `cargo tarpaulin` |
| Vulnerabilidades críticas | 0 | Auditoría externa |
| Tiempo de sync cross-chain | <5 min | Monitoreo IBC |
| Uptime del protocolo | >99.9% | Grafana |
| Satisfacción de usuario | >4.5/5 | Encuestas |

---

Este roadmap está diseñado para ser **ejecutable incrementalmente**, donde cada fase construye sobre la anterior y entrega valor tangible. La priorización está alineada con **riesgos regulatorios primero, funcionalidad después, y UX al final**, que es el orden correcto para un proyecto RWA que manejará activos del mundo real.
