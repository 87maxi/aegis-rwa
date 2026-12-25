# Auditoría Profunda + Roadmap de Refactorización — `aegis-rwa`
**Alcance funcional exhaustivo · Criterios por sistema · Manifiesto de eliminación · Roadmap jerárquico con criterios de aceptación sin ambigüedad**

Repo auditado: `github.com/87maxi/aegis-rwa` (renombrado; contenido = monolito de 8 programas). Fecha de auditoría: 26-dic-2026.

---

# PARTE I — AUDITORÍA PROFUNDA DEL ESTADO ACTUAL

## 1.1 Inventario real de componentes

| Capa | Componente | Estado real | Decisión |
| :--- | :--- | :--- | :--- |
| Programs | `solana-rwa` (token custom) | Funcional pero obsoleto vs Token-2022 | **ELIMINAR** (reemplazar por Token-2022 + `asset-registry`) |
| Programs | `identity-registry` | Self-attestation, no KYC | **MOVER** a compliance |
| Programs | `compliance-aggregator` | Reglas hardcodeadas, redundante | **ELIMINAR** (fusionar en hook+compliance) |
| Programs | `compliance-oracle` | OFAC demo (100 addr), PEP solo flag | **MOVER** a compliance |
| Programs | `credential-issuer` | Lifecycle credencial (compliance) | **MOVER** a compliance |
| Programs | `compliance-hook` | **Stub** con eventos falsos + access control roto | **REFACTORIZAR** (gate real) |
| Programs | `reserve-oracle` | PoR básico | **REFACTORIZAR** (endurecer, RWA-owned) |
| Programs | `pyth-mock` | Mock de precios | **REUBICAR** a `tests/mocks` (dev-only) |
| solana-rwa/ | `deploy.sh` | Script manual legado | **ELIMINAR** (txtx lo reemplaza) |
| solana-rwa/ | `idl_*.json` (raíz) | Artefactos generados commiteados | **ELIMINAR** + gitignore |
| solana-rwa/ | `keys/*.json` | **Keypairs commiteados** (3 para 8 programs) | **ELIMINAR del repo** + gitignore (seguridad) |
| solana-rwa/ | `runbooks/identity-initialization`, `compliance-initialization` | De compliance | **MOVER/ELIMINAR** aquí |
| solana-rwa/ | `runbooks/token-initialization`, `deployment` | De RWA pero para token custom | **REFACTORIZAR** a Token-2022 |
| tests | `token-program.ts` (819 líneas, Mocha) | Tests del token custom | **ELIMINAR** (reescribir Bankrun/Token-2022) |
| tests | `security/identity-registry-security.ts`, `compliance-aggregator-security.ts` | De compliance | **MOVER/ELIMINAR** aquí |
| tests | `security/solana-rwa-security.ts`, `pda-enforcement.ts` | De RWA pero token custom | **REFACTORIZAR** a Token-2022/hook |
| web/hooks | `useIdentityActions`, `useComplianceActions`/`useComplianceOperations` | UI de compliance | **ELIMINAR** aquí (portal compliance) |
| web/hooks | `useTokenActions` (1500+ líneas, token custom) | Legacy | **ELIMINAR** (reescribir con SPL Token-2022) |
| web/anchor | `identity.ts`, `compliance.ts`, `solana-rwa.ts`, `pdas.ts` (parsers custom) | Legacy/compliance | **ELIMINAR** |
| web/utils | parsers byte-offset (TokenState/Balance/Frozen/Agent) | Layouts custom | **ELIMINAR** (SPL layouts) |
| web/wallet | `WalletProvider-legacy.tsx` | **Backup muerto explícito** | **ELIMINAR** |
| web/wallet | `logger.ts`/`EthereumShield` (exports deprecated) | Dead code | **ELIMINAR** si no referenciado |
| web/components | `WalletDebugPanel` | Dev-tool con historial de infinite-loop | **RECORTAR** (dev-only) o eliminar |
| web | deps: React 19→18, Tailwind v4→v3, Next 14, sin wallet-standard, sin Turbopack | Inestabilidad de deps | **ESTABILIZAR** (fijar stack) |
| docs | ARQUITECTURA/DESPLIEGUE/USUARIO_GUIDE | Mezclan RWA+KYC | **REFACTORIZAR** a RWA-only |
| plans/ | 4 planes históricos | Obsoletos | **ELIMINAR/ARCHIVAR** |
| README | Describe 3 programs; hay 8; claims "Operational" | Drift + overclaim | **REESCRIBIR** |

## 1.2 Hallazgos de seguridad/calidad (severidad)

| ID | Sev | Hallazgo | Evidencia |
| :--- | :--- | :--- | :--- |
| A-01 | 🔴 Crítico | `compliance-hook.transfer_hook` es stub: KYC/OFAC/price/attestation solo `msg!`; eventos reportan flags de config como "resultados" (`kyc_valid: config.kyc_required`) | lib.rs hook |
| A-02 | 🔴 Crítico | `update_config`/pause sin `has_one=authority`: cualquiera apaga KYC/OFAC o pausa | contexts.rs |
| A-03 | 🔴 Crítico | Interfaz TransferHook inválida (`CpiContext`, sin `#[interface]`, sin fallback, sin ExtraAccountMetaList) → no invocable por Token-2022 | lib.rs hook |
| A-04 | 🔴 Crítico | Keypairs de programas commiteados en `keys/` | keys/*.json |
| A-05 | 🟠 Alto | `identity-registry` self-attestation presentada como KYC | identity lib.rs |
| A-06 | 🟠 Alto | `compliance-oracle` OFAC cap 100 + PEP solo flag | compliance-oracle |
| A-07 | 🟠 Alto | Token custom duplica Token-2022 (deuda estructural) | solana-rwa |
| A-08 | 🟡 Medio | `WalletProvider-legacy.tsx` + exports deprecated = dead code | web/wallet |
| A-09 | 🟡 Medio | `idl_*.json` y `deploy.sh` commiteados = artefactos/legado | raíz solana-rwa |
| A-10 | 🟡 Medio | Drift README/docs + claims "82 tests/Operational" sin evidencia integración | README/docs |
| A-11 | 🟡 Medio | Inestabilidad de deps frontend (downgrades sucesivos) | commits web |

---

# PARTE II — CARTA DE ALCANCE FUNCIONAL EXHAUSTIVA

## 2.1 `aegis-rwa`: capacidades IN-scope con criterios funcionales precisos

Cada capacidad define: entradas, salidas, invariantes, permisos, errores. Esto es el **contrato funcional** del sistema.

### F1 — Representación del activo
- **Entradas:** `name, symbol, decimals, uri, asset_class, max_supply, reserve_oracle, price_feed`.
- **Salidas:** mint Token-2022 + PDA `AssetConfig`.
- **Invariantes:** `decimals ≤ 9`; `max_supply > 0`; un mint por AssetConfig; AssetConfig referencia mint existente.
- **Permisos:** creator = owner inicial.
- **Errores:** `InvalidDecimals`, `InvalidSupply`, `MintMismatch`.

### F2 — Ciclo de vida del activo
- **Operaciones:** mint, transfer, burn, freeze, unfreeze, clawback, close-mint.
- **Invariantes:** `total_supply ≤ max_supply`; balances ≥ 0; transfer requiere gate compliance `allowed`; clawback solo clawback-authority; freeze bloquea transfer; close-mint solo con supply=0.
- **Permisos:** mint/burn=mint-agent; freeze=freeze-authority; clawback=clawback-authority; transfer=holder (sujeto a gate).
- **Errores:** `SupplyExceeded`, `InsufficientBalance`, `AccountFrozen`, `Unauthorized`, `GateDenied`.

### F3 — Respaldo (backing)
- **PoR:** attestation multi-sig m-de-n; `reserves ≥ total_supply`; staleness ≤ umbral.
- **Precio:** feed Pyth; staleness ≤ umbral; confidence ≤ umbral.
- **Invariantes:** transfer/mint bloqueados si backing inválido/stale; circuit-breaker pausa activo.
- **Permisos:** attestors registrados; pause=authority.
- **Errores:** `InsufficientReserves`, `StaleAttestation`, `StalePrice`, `LowConfidence`, `BackingPaused`.

### F4 — Gate de cumplimiento (CONSUMIDOR)
- **Entradas:** `credentialRef, sender, receiver, amount, nullifier, algoVersion`.
- **Salidas:** veredicto de compliance `{allowed, reason, attestationId}`.
- **Invariantes:** RWA **no** computa identidad; solo aplica el veredicto; consume nullifier vía compliance; emite `GateResult` con attestationId.
- **Permisos:** hook invocable por Token-2022; config solo authority.
- **Errores:** mapeo 1:1 de `GateReason` compartido.

### F5 — Gobernanza del activo
- **Roles:** owner, mint-agent, freeze-authority, clawback-authority.
- **Invariantes:** transferencia de rol requiere rol actual; roles separados; parámetros (max_transfer, supply) solo owner.
- **Errores:** `Unauthorized`, `SameAuthority`.

### F6 — Superficie de operación
- **UI:** deploy/manage activo + estado de gate + backing. **Sin** flujos KYC/credenciales/PII.
- **Ops:** runbooks txtx RWA-only; CI < 5 min.

## 2.2 `aegis-rwa`: OUT-of-scope (propiedad de compliance) — lista prohibitiva

| # | Prohibido en aegis-rwa | Criterio de verificación |
| :-- | :--- | :--- |
| X1 | Identity proofing / KYC / DID↔wallet binding | ningún módulo `identity*` |
| X2 | issue/revoke/suspend/expiry de credenciales | ningún módulo `credential*` |
| X3 | screening AML / OFAC / PEP / risk scoring | ningún módulo `sanction*`/`aml*`/`screen*` |
| X4 | storage de PII / vault | ningún módulo `pii*`/`vault*` |
| X5 | generación de proofs ZK / circuits / prover | ningún `circuits/`/`prover/` |
| X6 | ownership de nullifier registry / verificación ZK como servicio | nullifier solo se consume vía interfaz |
| X7 | travel rule / monitoring / reporting | ningún módulo `travel*`/`monitor*` |

**Regla:** RWA consume veredictos; nunca recomputa identidad, nunca guarda PII, nunca emite credenciales, nunca genera proofs.

## 2.3 `aegis-compliance`: responsabilidades (lo que RWA NO hace)

Identidad/KYC (proofing, niveles, binding), credenciales (issue/revoke/suspend/expiry), screening (OFAC/PEP/risk), PII (vault TEE), ZK (circuits+prover+verifier+nullifier), travel rule/monitoring/reporting. Expone fachada `check_transfer` y eventos de credencial/revocación.

## 2.4 Contrato de frontera (`aegis-shared`)

```ts
interface ComplianceGateRequest { credentialRef; sender; receiver; amount; nullifier: u8[32]; algoVersion; }
interface ComplianceGateResponse { allowed: boolean; reason: GateReason; attestationId; nullifierConsumed: boolean; }
enum GateReason { Ok, NoCredential, CredentialExpired, CredentialRevoked, Sanctioned, NullifierReplayed, AmountExceeded, OracleStale, Paused }
```
Interacción: hook RWA → CPI fachada compliance (o permit firmado ed25519 fast-path). Audit trail unido por `attestationId`.

---

# PARTE III — MANIFIESTOS DE ELIMINAR / MOVER / REFACTORIZAR

## 3.1 ELIMINAR completamente (rutas exactas)
```
solana-rwa/programs/solana-rwa/            # token custom → Token-2022
solana-rwa/programs/compliance-aggregator/ # redundante
solana-rwa/deploy.sh
solana-rwa/idl_*.json
solana-rwa/keys/*.json                     # + gitignore (seguridad)
solana-rwa/tests/token-program.ts
solana-rwa/tests/security/identity-registry-security.ts
solana-rwa/tests/security/compliance-aggregator-security.ts
solana-rwa/runbooks/identity-initialization/
solana-rwa/runbooks/compliance-initialization/
web/src/hooks/useIdentityActions.ts
web/src/hooks/useComplianceActions.ts (y useComplianceOperations.ts)
web/src/hooks/useTokenActions.ts
web/src/anchor/identity.ts
web/src/anchor/compliance.ts
web/src/anchor/solana-rwa.ts
web/src/anchor/pdas.ts
web/src/utils/*parsers* (TokenState/Balance/Frozen/Agent)
web/src/wallet/WalletProvider-legacy.tsx
web/src/wallet/logger.ts + EthereumShield (si no referenciados)
plans/                                     # archivar fuera del repo
```
**Justificación:** refactorizar estos generaría código legado/muerto. Token-2022 y SPL layouts hacen obsoletos los parsers/custom-token; la UI/programas de identidad pertenecen a otro sistema; los artefactos/keys no deben vivir en el repo.

## 3.2 MOVER a `aegis-compliance`
```
solana-rwa/programs/identity-registry/
solana-rwa/programs/compliance-oracle/
solana-rwa/programs/credential-issuer/
solana-rwa/tests/security/identity-registry-security.ts (como base)
solana-rwa/runbooks/identity-initialization/
solana-rwa/runbooks/compliance-initialization/
web/src/hooks/useIdentityActions.ts + useComplianceActions.ts (como base del portal)
web/src/anchor/identity.ts + compliance.ts (como base)
```

## 3.3 REFACTORIZAR / CREAR
```
solana-rwa/programs/compliance-hook/   → gate real (Fase 4)
solana-rwa/programs/reserve-oracle/    → endurecer (Fase 3)
solana-rwa/programs/asset-registry/    → NUEVO (AssetConfig + roles) (Fase 2)
solana-rwa/programs/pyth-mock/         → mover a tests/mocks (dev-only)
solana-rwa/runbooks/{deployment,token-initialization}/ → Token-2022
solana-rwa/tests/security/{solana-rwa-security,pda-enforcement}.ts → Token-2022/hook
web/src/hooks/useAssetActions.ts       → NUEVO (SPL Token-2022)
web/src/anchor/token2022.ts            → NUEVO (SPL)
web/src/app/{deploy,manage}/           → RWA-only + gate/backing status
docs/*, README                          → RWA-only
```

---

# PARTE IV — ROADMAP JERÁRQUICO Y EVOLUTIVO (criterios de aceptación sin ambigüedad)

Cada fase = Epic → Tópicos → AC numerados (observables/comandables). Una fase **no cierra** si algún AC falla.

## FASE 0 — Higiene, seguridad y frontera (Epic: saneamiento)
**Tópicos:** 0.1 eliminar dead code; 0.2 remover keys/idl/deploy.sh + gitignore; 0.3 lint de frontera; 0.4 estabilizar deps frontend; 0.5 README/alcance.
**AC:**
- AC-0.1: `git ls-files | grep -E 'WalletProvider-legacy|deploy.sh|idl_.*json|keys/.*json'` devuelve **vacío**.
- AC-0.2: `.gitignore` contiene `keys/`, `idl_*.json`, `target/`, `.anchor/`; `git status` limpio tras build.
- AC-0.3: script `check-boundary.sh` falla si `programs/` o `web/src` contienen `identity|credential|sanction|aml|pii|vault|circuits|prover`; en Fase 0 se permite solo como lista de "pendiente de mover" y el script reporta conteo; al final de Fase 1 conteo=0.
- AC-0.4: `web/package.json` fija Next 14 + React 18 + Tailwind 3 (sin rangos abiertos); `npm ci && npm run build` exit 0.
- AC-0.5: README lista exactamente el alcance F1–F6 y la lista prohibitiva X1–X7; sin claims "Operational/Production".
**Exit gate:** todos AC-0.x passing; commit "chore: purge dead code & secrets".

## FASE 1 — Recorte a RWA-only + shared (Epic: separación)
**Tópicos:** 1.1 mover programas compliance; 1.2 eliminar aggregator; 1.3 crear `aegis-shared`; 1.4 recortar web hooks/anchor; 1.5 recortar runbooks/tests.
**AC:**
- AC-1.1: `ls solana-rwa/programs` == {`compliance-hook`, `reserve-oracle`, `pyth-mock`} (3); ningún `identity-registry|credential-issuer|compliance-oracle|compliance-aggregator|solana-rwa`.
- AC-1.2: `check-boundary.sh` exit 0 (conteo módulos prohibidos = 0).
- AC-1.3: `aegis-shared` publicado v0.1 con `ComplianceGateRequest/Response/GateReason`; `aegis-rwa` lo importa; `cargo build --workspace` exit 0.
- AC-1.4: `web/src/hooks` == {`useAssetActions`(stub), `useSolanaConnection`, `useWalletManager`}; `web/src/anchor` sin `identity.ts|compliance.ts|solana-rwa.ts|pdas.ts`.
- AC-1.5: `runbooks/` == {`deployment`, `token-initialization`}; `tests/security/` sin identity/aggregator.
**Exit gate:** AC-1.1..1.5 passing; repo = RWA-only.

## FASE 2 — Núcleo Token-2022 + asset-registry (Epic: activo)
**Tópicos:** 2.1 crear mint Token-2022 con extensiones; 2.2 `asset-registry` (AssetConfig+roles); 2.3 lifecycle; 2.4 clawback; 2.5 tests.
**AC:**
- AC-2.1: script crea mint con extensiones {PermanentDelegate, TransferHook, MintCloseAuthority}; query de extensiones devuelve las 3 presentes.
- AC-2.2: PDA `AssetConfig{mint, reserve_oracle, price_feed, max_supply, roles, paused}` creado; `mint` coincide con mint Token-2022.
- AC-2.3: mint/transfer/burn/freeze/unfreeze funcionan; `total_supply ≤ max_supply` siempre; transfer con gate mock `allowed=true` pasa.
- AC-2.4: clawback mueve balance a custodia **solo** con clawback-authority; con otro signer → error `Unauthorized`; evento `ClawbackExecuted` emitido.
- AC-2.5: suite Bankrun lifecycle+clawback+freeze ≥ 12 tests, 100% passing; `cargo clippy -D warnings` exit 0.
**Exit gate:** AC-2.1..2.5 passing.

## FASE 3 — Backing (Epic: respaldo)
**Tópicos:** 3.1 PoR multi-sig; 3.2 precio Pyth+mock; 3.3 gate backing; 3.4 circuit breaker.
**AC:**
- AC-3.1: PoR actualiza solo con ≥ m de n firmas; con m-1 → `QuorumNotReached`; evento con firmantes.
- AC-3.2: transfer bloqueada si `reserves < total_supply` → `InsufficientReserves`; si attestation age > umbral → `StaleAttestation`.
- AC-3.3: precio age > umbral → `StalePrice`; confidence > umbral → `LowConfidence`; ambos bloquean transfer/mint.
- AC-3.4: fallo de oráculo activa `BackingPaused`; autoridad puede un-pause; tests cubren pause+recover.
- AC-3.5: suite Mollusk+Bankrun backing ≥ 10 tests passing.
**Exit gate:** AC-3.1..3.5 passing.

## FASE 4 — Gate de cumplimiento real (Epic: conexión)
**Tópicos:** 4.1 interfaz TransferHook correcta; 4.2 CPI fachada compliance / permit; 4.3 access control; 4.4 enforcement límites+nullifier; 4.5 eventos reales; 4.6 integración cross-project.
**AC:**
- AC-4.1: hook usa `#[interface(spl_transfer_hook_interface::execute)]` + fallback + ExtraAccountMetaList; una transfer Token-2022 real invoca el hook (test Bankrun lo demuestra).
- AC-4.2: con compliance mock: sin credencial→`NoCredential`; revocada→`CredentialRevoked`; sancionada→`Sanctioned`; nullifier replay→`NullifierReplayed`; amount>max→`AmountExceeded`; válida→transfer ejecutada.
- AC-4.3: `update_config`/pause/unpause con signer ≠ authority → `Unauthorized`; con authority → ok. (`has_one` presente.)
- AC-4.4: hook no importa módulos prohibidos (check-boundary exit 0); nullifier consumido vía compliance (RWA no lo almacena como owner).
- AC-4.5: evento `GateResult{allowed, reason, attestationId, nullifier}` coincide con veredicto real (no flags de config).
- AC-4.6: CU de transfer+hook ≤ budget (medido, ≤ 200k o el límite configurado); test de integración RWA↔compliance (staging) passing.
**Exit gate:** AC-4.1..4.6 passing. **Esta es la fase que elimina A-01/A-02/A-03.**

## FASE 5 — Contrato y SDK (Epic: acoplamiento controlado)
**Tópicos:** 5.1 shared v1; 5.2 compliance-sdk read-only; 5.3 algo-registry; 5.4 audit trail; 5.5 contract-tests.
**AC:**
- AC-5.1: `aegis-shared` v1 pinned; cambiar un campo del esquema rompe CI (schema-compat test).
- AC-5.2: test de ownership: RWA nunca escribe accounts de compliance (assert en test).
- AC-5.3: eventos RWA incluyen `attestationId` linkeable a evento compliance.
- AC-5.4: contract-tests both-sides passing; mapeo `GateReason` 1:1.
**Exit gate:** AC-5.1..5.4 passing.

## FASE 6 — Frontend y ops RWA-only (Epic: superficie)
**Tópicos:** 6.1 UI activo; 6.2 gate/backing status; 6.3 runbooks txtx; 6.4 CI; 6.5 wallets.
**AC:**
- AC-6.1: frontend no renderiza flujos KYC/credenciales/PII (test E2E: rutas identity/* → 404 o ausentes).
- AC-6.2: /manage muestra `gate.allowed/reason` y `reserves/price/staleness`.
- AC-6.3: `txtx run deployment --env localnet` + `token-initialization` exit 0 con 1 comando cada uno.
- AC-6.4: GitHub Actions RWA completo < 5 min; exit 0.
- AC-6.5: Playwright: conectar Backpack/Phantom + deploy + transfer (gate ok) passing.
**Exit gate:** AC-6.1..6.5 passing.

## FASE 7 — Calidad, auditoría, readiness (Epic: confianza)
**Tópicos:** 7.1 cobertura; 7.2 integración cross-project; 7.3 chaos; 7.4 auditoría; 7.5 docs.
**AC:**
- AC-7.1: cobertura ≥ 90% (Mollusk+Bankrun+Playwright); `cargo clippy -D warnings` exit 0.
- AC-7.2: suite integración RWA↔compliance real passing (gate bloquea/permite según veredicto).
- AC-7.3: chaos: caída de compliance/oráculo → gate bloquea (fail-safe) y recover funciona.
- AC-7.4: auditoría externa sin críticos/altos abiertos.
- AC-7.5: docs/README/CHANGELOG sincronizados; ADRs por decisión; sin overclaims.
**Exit gate:** AC-7.1..7.5 passing → mainnet-ready.

---

# PARTE V — DEPENDENCIAS, TIMELINE, GUARDRAILS

```
F0 ─► F1 ─► F2 ─► F3 ─► F4 ─► F5 ─► F6 ─► F7
        └────────── F5 (esquema) puede iniciar tras F1 ──────────┘
```
| Fase | Semanas | Hito |
| :-- | :-- | :-- |
| F0 | 0.5 | Repo limpio, sin secrets/dead code |
| F1 | 1 | RWA-only + shared v0.1 |
| F2 | 2 | Token-2022 + asset-registry + clawback |
| F3 | 2 | Backing gate |
| F4 | 2 | Gate real (cierra A-01/02/03) |
| F5 | 1 | Contrato v1 |
| F6 | 1.5 | UI/ops RWA |
| F7 | 2 | Auditoría + readiness |
Total ≈ 12 semanas.

**Guardrails permanentes (CI):** `check-boundary.sh` (prohíbe módulos X1–X7); schema-compat test; ownership-boundary test; `clippy -D warnings`; cobertura ≥ 90%; gitignore de keys/idl. Estos garantizan que la separación RWA/compliance **no se erosione** con el tiempo.

**Riesgos clave:** (1) CU del hook con CPI múltiple → mitigar con permit firmado; (2) match Noir/verifier si compliance usa ZK → contract-test; (3) deps frontend inestables → fijar en F0; (4) migración Token-2022 rompe UI → rewrite hooks en F2/F6 con tests E2E.

---

## Veredicto
El repo actual es un monolito RWA+compliance con dead code y secrets commiteados. La refactorización correcta es: **eliminar** token custom/aggregator/parsers/UI-identity/keys/idl/deploy.sh/legacy; **mover** identity/credential/oracle-compliance a `aegis-compliance`; **refactorizar** hook+reserve-oracle y **crear** asset-registry+Token-2022+shared. El roadmap F0–F7 con los AC numerados garantiza una transición sin ambigüedad y sin generar código legado. `aegis-rwa` queda como capa de activo pura; `aegis-compliance` como capa de identidad/compliance; unidos solo por `aegis-shared`.
