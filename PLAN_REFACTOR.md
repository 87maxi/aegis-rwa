# PLAN DE REFACTORIZACIÓN - AEGIS RWA
## Auditoría Técnica Exhaustiva + Roadmap de Implementación

**Fecha:** 2026-12-25  
**Estado:** Auditado - Listo para implementación  
**Severidad Crítica:** 5 problemas bloqueantes identificados

---

## 📋 EJECUTIVO

### Problemas Críticos Identificados

| ID | Severidad | Componente | Problema | Impacto |
|----|-----------|------------|----------|---------|
| **SEC-001** | 🔴 CRÍTICO | `compliance-hook` | `transfer_hook` es STUB sin validación real | Cualquier transferencia pasa sin KYC/OFAC |
| **SEC-002** | 🔴 CRÍTICO | `compliance-hook` | `update_config` sin `has_one=authority` | Cualquier persona puede apagar KYC/OFAC |
| **SEC-003** | 🔴 CRÍTICO | `compliance-hook` | `TransferHook` firma incorrecta para Token-2022 | Hook NO es invocable por Token-2022 |
| **SEC-004** | 🔴 CRÍTICO | `rwa.config.yaml` | Program IDs hardcodeados inconsistentes | Docs vs implementación mismatch |
| **SEC-005** | 🟠 ALTO | `reserve-oracle` | Quorum hardcodeado `>= 3` vs config `min_quorum` | Inconsistencia seguridad |

### Hallazgos Técnicos de Complejidad

| Componente | Problema | Complejidad | Mejora |
|------------|----------|-------------|--------|
| `compliance-aggregator` | Arrays de módulos rígidos | O(5) fijo | O(1) dinámico |
| `reserve-oracle` | Bucles manuales de array | O(n) explícito | Array methods |
| `identity-registry` | Parsers de byte-offset | O(n) complejo | SPL layouts |
| `web/anchor` | Parsers custom TokenState | 800+ líneas | 0 (SPL nativo) |

---

## 🚨 PROBLEMAS CRÍTICOS DE SEGURIDAD

### SEC-001: `transfer_hook` Stub sin Validación Real

**Ubicación:** `solana-rwa/programs/compliance-hook/src/lib.rs:111-165`

**Código Actual:**
```rust
pub fn transfer_hook<'a>(
    ctx: CpiContext<'a, 'a, 'a, 'a, contexts::TransferHook<'a>>,
    _transfer_hook_data: Vec<u8>,
) -> Result<()> {
    let config = &ctx.accounts.config;
    let sender = ctx.accounts.sender.to_account_info();
    let receiver = ctx.accounts.receiver.to_account_info();

    msg!("TransferHook validation started");

    if config.paused {
        // ✅ PAUSE CHECK WORKS
        return Err(ErrorCode::TransferPaused.into());
    }

    // ❌ KYC - SOLO msg!(), SIN VALIDACIÓN
    if config.kyc_required {
        msg!("Performing KYC verification");
    }

    // ❌ OFAC - SOLO msg!(), SIN VALIDACIÓN  
    if config.ofac_check {
        msg!("Performing OFAC/sanctions check");
    }

    // ❌ PRICE - SOLO msg!(), SIN VALIDACIÓN
    if config.price_feed_id.is_some() {
        msg!("Performing price validation");
    }

    // ❌ ATTESTATION - SOLO msg!(), SIN VALIDACIÓN
    if config.attestation_pda.is_some() {
        msg!("Performing reserve attestation check");
    }

    // ❌ SIEMPRE APROBADO
    emit!(TransferValidated { ... });
    emit!(TransferComplianceCheck { 
        kyc_valid: config.kyc_required,  // ❌ FALSO: Config no es resultado
        ofac_valid: config.ofac_check,    // ❌ FALSO
        price_valid: config.price_feed_id.is_some(),  // ❌ FALSO
        attestation_valid: config.attestation_pda.is_some(),  // ❌ FALSO
        allowed: true,  // ❌ SIEMPRE true
        ...
    });

    Ok(())  // ❌ Transfer siempre permitida
}
```

**Problema:**
1. Las validaciones KYC/OFAC/Price/Attestation son NULAS - solo emiten `msg!()`
2. Los eventos reportan `kyc_valid: config.kyc_required` - el CONFIG no el RESULTADO
3. La transfer SIEMPRE se aprueba (`allowed: true`, `Ok(())`)

**Impacto:** Cualquier persona puede transferir tokens sin KYC, sin pasar OFAC, sin validación de precios o reservas.

**Fix Requerido:**
```rust
// Implementar CPI real a módulos de compliance
// Verificar credenciales, listas OFAC, oráculos, attestation
// Retornar Err() si alguna validación falla
```

---

### SEC-002: `update_config` Sin `has_one=authority`

**Ubicación:** `solana-rwa/programs/compliance-hook/src/contexts.rs:70-93`

**Código Actual:**
```rust
/// Context for update_config instruction
#[derive(Accounts)]
#[instruction(bump: u8)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"config"],
        bump = bump,  // ⚠️ Solo verifica bump, NO authority
    )]
    pub config: Account<'info, ConfigAccount>,

    pub authority: Signer<'info',  // ⚠️ NO hay has_one=authority constraint

    pub system_program: Program<'info, System>,
}
```

**Problema:**
- `has_one = authority` constraint NO existe
- Cualquier signer puede actualizar el config
- Cualquier persona puede:
  - Apagar `kyc_required = false`
  - Apagar `ofac_check = false`
  - Pausar/transfers (`paused = true`)
  - Cambiar `max_transfer_amount = None` (ilimitado)

**Impacto:** **COMPLETA COMPROMISIÓN DEL SISTEMA** - Cualquier persona controla compliance.

**Fix Requerido:**
```rust
#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"config"],
        bump = bump,
        has_one = authority  // ✅ agregar this
    )]
    pub config: Account<'info, ConfigAccount>,

    pub authority: Signer<'info>,  // ✅ ahora verificado

    pub system_program: Program<'info, System>,
}
```

---

### SEC-003: `TransferHook` Firma Incorrecta para Token-2022

**Ubicación:** `solana-rwa/programs/compliance-hook/src/contexts.rs:142-165`

**Firma Actual (INVÁLIDA):**
```rust
/// Context for TransferHook instruction (Token-2022 callback)
#[derive(Accounts)]
pub struct TransferHook<'info> {
    #[account(seeds = [b"config"], bump)]
    pub config: Account<'info, ConfigAccount>,

    #[account(mut)]
    pub sender: AccountInfo<'info>,

    #[account(mut)]
    pub receiver: AccountInfo<'info>,

    pub mint: AccountInfo<'info>,

    pub token_program: Program<'info, Token2022>,
}
```

**Problema:**
1. **No tiene `#[interface(spl_transfer_hook_interface::execute)]`** - Token-2022 no lo reconoce
2. **Sin `ExtraAccountMetaList`** - Token-2022 pasa extra accounts que se pierden
3. **Sin fallback** - Si hay error, no hay recovery path
4. **No es invocable por Token-2022** - El hook nunca será llamado

**Firma Requerida:**
```rust
#[interface(spl_transfer_hook_interface::execute)]
pub struct TransferHook<'info> {
    #[account(seeds = [b"config"], bump)]
    pub config: Account<'info, ConfigAccount>,

    #[account(mut)]
    pub sender: AccountInfo<'info>,

    #[account(mut)]
    pub receiver: AccountInfo<'info>,

    pub mint: AccountInfo<'info>,

    pub token_program: Program<'info, Token2022>,

    #[account(signer)]
    pub authority: Signer<'info>,

    /// Extra accounts from Token-2022
    #[account(constraint = extra_accounts.try_borrow() == &[])]
    pub extra_accounts: Option<ExtraAccountMetaList<'info>>,
}
```

**Impacto:** El hook **NUNCA** será invocado por Token-2022, compliance es inexistente.

---

### SEC-004: Program IDs Hardcodeados Inconsistentes

**Ubicación:** `solana-rwa/rwa.config.yaml:20-25`

**Config Actual:**
```yaml
programs:
  localnet:
    compliance_aggregator: tP5foGHT8LVSF7L4NNqW9b1SsATunKcCfPbjNVv2ZwF  # ❌ WRONG
    identity_registry: HTDMcmLinvhDRGWKPUoshVxtT6nkMNCKzaCn9hhW8nSU  # ❌ WRONG
    solana_rwa: x6uwJC9QEQRjNDJ1nY6BmxiHh33yhgBJr3G5FGWE9R8U  # ❌ WRONG
```

**IDs Reales (de Anchor.toml):**
```toml
[programs.localnet]
compliance_aggregator = "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
compliance_hook = "6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS"
compliance_oracle = "2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa"
identity_registry = "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
pyth_mock = "5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU"
reserve_oracle = "66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc"
solana_rwa = "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
```

**Problema:**
- 100% de mismatch entre configs
- `rwa.config.yaml` tiene IDs wrong
- `Anchor.toml` tiene IDs correctos
- Cualquier deployment seguiría `rwa.config.yaml` → deployment fallido

**Impacto:** Deployment fallido, programs no encontrados.

---

### SEC-005: Quorum Hardcodeado vs Config

**Ubicación:** `solana-rwa/programs/reserve-oracle/src/lib.rs:96`

**Código Actual:**
```rust
// Config tiene:
pub min_quorum: u16,  // Configuratable, default 3

// Pero validation es hardcodeado:
if attestation.signature_count >= 3 {  // ❌ HARDCODED
    attestation.quorum_reached = true;
    emit!(QuorumReached { ... });
}
```

**Problema:**
- User puede configurar `min_quorum = 5` (más seguro)
- Pero el código usa `>= 3` siempre
- Config ignored, hardcode reigns

**Fix Requerido:**
```rust
if attestation.signature_count >= config.min_quorum {
    attestation.quorum_reached = true;
    ...
}
```

---

## 🔧 PROBLEMAS DE COMPLEJIDAD ALGORÍTMICA

### PERF-001: Bucles Manuales de Array en `reserve-oracle`

**Ubicación:** `solana-rwa/programs/reserve-oracle/src/lib.rs:40-47`

**Código Actual (Ineficiente):**
```rust
// Convert Vec to array - manual loop, error-prone
let mut idx = 0;
for c in custodians.iter() {
    attestation.custodians[idx] = *c;  // ❌ Manual indexing
    idx += 1;  // ❌ Manual increment
}
```

**Mejora (Array methods):**
```rust
// ✅ Array::try_from() es safer y más legible
attestation.custodians = custodians.try_into()
    .map_err(|_| ErrorCode::MaxCustodiansExceeded)?;
```

**Beneficio:** Menos bugs, más legible, aprovecha Rust type system.

---

### PERF-002: Parsers Custom de Byte-Offset en Web

**Ubicación:** `web/src/anchor/parsers.ts`

**Problema:**
- 800+ líneas de parsers manuales para `TokenState`, `Balance`, `Frozen`, `Agent`
- Cada parser: `offset += 32`, `offset += 8`, etc.
- Error-prone si layout cambia

**Código Actual:**
```typescript
// TokenState layout - 800+ lines
export function parseTokenState(buffer: Buffer): TokenState {
  let offset = 8; // Discriminator
  const owner = buffer.slice(offset, offset + 32); offset += 32;
  const freezeAuthority = buffer.slice(offset, offset + 32); offset += 32;
  const totalSupply = buffer.readBigUInt64LE(offset); offset += 8;
  const name = buffer.slice(offset, offset + 32); offset += 32;
  const symbol = buffer.slice(offset, offset + 8); offset += 8; // Reduced
  const tokenId = buffer.slice(offset, offset + 16); offset += 16;
  const decimals = buffer.readUInt8(offset); offset += 1;
  const bump = buffer.readUInt8(offset); offset += 1;
  const _padding = buffer.slice(offset, offset + 6); offset += 6;
  // ... total 800+ lines
  return { owner, freezeAuthority, totalSupply, name, symbol, tokenId, decimals, bump };
}
```

**Mejora:**
- Usar SPL Token-2022 layouts nativos
- 800 líneas → 0 líneas (usar @solana/spl-token)
- Menos mantenimiento, menos bugs

---

### PERF-003: `TokenComplianceAccount` Array Rígido

**Ubicación:** `solana-rwa/programs/compliance-aggregator/src/states/token_compliance.rs`

**Código Actual:**
```rust
#[account(zero_copy)]
#[repr(C)]
pub struct TokenComplianceAccount {
    pub token: Pubkey,              // 32
    pub modules: [Pubkey; 5],       // ❌ Rígido, 5 fijo
    pub module_count: u8,           // 1
    pub bump: u8,                   // 1
    pub _padding: [u8; 6],          // 6
} // Total: 200 bytes
```

**Problema:**
- `modules: [Pubkey; 5]` - Máximo 5 modules
- User quiere 10 modules → imposible
- Array allocation wasted si solo 1 module

**Mejora:**
```rust
// Usar Array<'info, Module> dinámico
pub modules: Vec<Pubkey>,  // O usar MAX_MODULES configurables
```

---

## 📦 PROBLEMAS DE CONFIGURACIÓN

### CFG-001: Variables de Entorno No Definidas

**Ubicación:** Ningún `.env.example` o `.env` en proyecto

**Problema:**
- No hay archivos `.env.example` para desarrolladores
- Program IDs hardcodeados en `Anchor.toml` y `rwa.config.yaml`
- No hay `NEXT_PUBLIC_` variables para frontend

**Impacto:**
- Desconocido qué variables necesita el frontend
- Config inconsistent entre dev/prod
- Hardcoded IDs en múltiples archivos

**Fix Requerido:**
```bash
# web/.env.example
NEXT_PUBLIC_SOLANA_RPC_ENDPOINT=http://localhost:8899
NEXT_PUBLIC_SOLANA_NETWORK=localnet

# solana-rwa/.env
SOLANA_KEYPAIR_PATH=~/.config/solana/id.json
PROGRAM_ID_SOLANA_RWA=CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp
PROGRAM_ID_COMPLIANCE_HOOK=6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS
```

---

### CFG-002: Dependencias Frontend Inestables

**Ubicación:** `web/package.json`

**Dependencias Actuales (ESTABLES):**
```json
{
  "next": "14.2.16",     // ✅ Fijo - good
  "react": "18.3.1",     // ✅ Fijo - good
  "tailwindcss": "^3.4.15",  // ❌ Range open - could break
  "@coral-xyz/anchor": "^0.30.1",  // ❌ Range open
}
```

**Problema:**
- `^3.4.15` para Tailwind podría actualizar a 4.x breaking
- `^0.30.1` para Anchor podría actualizar a 0.31 breaking
- Commit history muestra downgrades sucesivos por breaking changes

**Mejora:**
```json
{
  "tailwindcss": "3.4.15",  // ✅ Fijo
  "@coral-xyz/anchor": "0.30.1",  // ✅ Fijo
}
```

---

## 🧹 CÓDIGO LEGADO Y INCONSISTENCIAS

### LEG-001: Parsers Custom vs SPL Token-2022

**Estado:** **LEGADO COMPLETO**

**Archivo:** `web/src/anchor/parsers.ts`

**Problema:**
- `TokenState`, `BalanceAccount`, `FrozenAccount`, `AgentAccount` parsers
- Token-2022 tiene layouts nativos
- Parsers custom duplican lógica que ya existe en SPL
- Si Token-2022 cambia layout → parsers deben actualizarse manualmente

**Acción:** ELIMINAR todos los parsers custom, usar SPL layouts.

---

### LEG-002: Hooks de Compliance Inconsistentes

**Ubicación:** `web/src/hooks/useIdentityActions.ts`, `useComplianceActions.ts`

**Problema:**
- `useIdentityActions` → llama a `identity-registry`
- `useComplianceActions` → llama a `compliance-aggregator`
- Estas funcionalidades PERTENECEN a `aegis-compliance`, no `aegis-rwa`
- `aegis-rwa` solo debería tener `useAssetActions`

**Impacto:**
- Monolito RWA+compliance violando separación de concerns
- Confusión sobre qué hace cada sistema

**Acción:** Mover a `aegis-compliance`, crear `useAssetActions` para RWA-only.

---

### LEG-003: Keypairs Committeadas (SEGURIDAD)

**Ubicación:** `solana-rwa/keypairs/`

**Archivos encontrados:**
- `compliance-hook.json`
- `compliance-oracle.json`
- `pyth-mock.json`
- `reserve-oracle.json`
- `compliance-aggregator-new.json`
- `compliance_hook-new.json`
- etc.

**Problema:**
- **KEYPAIRS EN REPO PÚBLICO**
- Cualquier persona puede firmar transacciones como authority
- **COMPROMISIÓN TOTAL DEL SISTEMA**

**Acción:** 
1. ELIMINAR todos keypairs del repo
2. Agregar `keypairs/` a `.gitignore`
3. Documentar en README: "Keyboards NEVER commit"

---

### LEG-004: IDLs Committeadas

**Ubicación:** `solana-rwa/idl_*.json`

**Archivos:**
- `idl_compliance_aggregator.json`
- `idl_identity_registry.json`

**Problema:**
- Artefactos de build commiteados
- Deberían generarse en CI
- Git history polluted con generated files

**Acción:** 
1. ELIMINAR IDLs del repo
2. Agregar `idl_*.json` a `.gitignore`
3. Generar en CI con `anchor idl build`

---

### LEG-005: `WalletProvider-legacy.tsx` Dead Code

**Ubicación:** `web/src/wallet/WalletProvider-legacy.tsx`

**Problema:**
- Archivo dead code con comentario `// Backup dead explícito`
- No referenciado en ningún lugar
- Confunde desarrolladores sobre cuál usar

**Acción:** ELIMINAR archivo + dead code en `logger.ts` / `EthereumShield`.

---

## 🎯 PLAN DE REFACTORIZACIÓN

### FASE 0 — Higiene y Seguridad (SEMANA 1)

#### Objetivo
Limpiar repo de dead code, secrets, y artefactos.

#### Tareas

| # | Tarea | Archivo(s) | Severidad |
|---|-------|------------|-----------|
| 0.1 | Eliminar keypairs del repo | `keypairs/*.json` | 🔴 CRÍTICO |
| 0.2 | Eliminar IDLs del repo | `idl_*.json` | 🟡 MEDIO |
| 0.3 | Eliminar WalletProvider-legacy | `web/src/wallet/WalletProvider-legacy.tsx` | 🟡 MEDIO |
| 0.4 | Agregar .gitignore actualizado | `.gitignore` | 🔴 CRÍTICO |
| 0.5 | Crear .env.example | `web/.env.example`, `solana-rwa/.env.example` | 🟡 MEDIO |

#### Criterios de Aceptación
- [ ] `git ls-files | grep keys/` → vacío
- [ ] `git ls-files | grep idl_` → vacío
- [ ] `WalletProvider-legacy.tsx` no existe
- [ ] `.gitignore` contiene `keypairs/`, `idl_*.json`, `target/`, `.anchor/`
- [ ] `.env.example` files existen

---

### FASE 1 — Corregir Problemas Críticos de Seguridad (SEMANA 2)

#### Objetivo
Fix SEC-001, SEC-002, SEC-003, SEC-004, SEC-005.

#### Tareas

| # | Tarea | Archivo | Impacto |
|---|-------|---------|---------|
| 1.1 | Fix `update_config` has_one constraint | `compliance-hook/src/contexts.rs` | 🔴 CRÍTICO |
| 1.2 | Implementar real transfer_hook validation | `compliance-hook/src/lib.rs` | 🔴 CRÍTICO |
| 1.3 | Corregir TransferHook signature | `compliance-hook/src/contexts.rs` | 🔴 CRÍTICO |
| 1.4 | Fix program IDs en rwa.config.yaml | `solana-rwa/rwa.config.yaml` | 🔴 CRÍTICO |
| 1.5 | Fix quorum hardcodeado | `reserve-oracle/src/lib.rs` | 🟠 ALTO |

#### Criterios de Aceptación
- [ ] `update_config` rejects non-authority signer
- [ ] `transfer_hook` validates KYC/OFAC/price/attestation
- [ ] TransferHook invocable por Token-2022 (test passing)
- [ ] Program IDs consistentes en todos los archivos
- [ ] `min_quorum` respected en attestation

---

### FASE 2 — Limpiar Código Legado (SEMANA 3)

#### Objetivo
Eliminar parsers custom, dead code, hooks legacy.

#### Tareas

| # | Tarea | Archivo(s) |
|---|-------|------------|
| 2.1 | Eliminar parsers custom | `web/src/anchor/parsers.ts` |
| 2.2 | Mover hooks legacy a compliance | `web/src/hooks/useIdentityActions.ts`, `useComplianceActions.ts` |
| 2.3 | Eliminar IDLs y keypairs commiteados | `.gitignore` update |
| 2.4 | Eliminar dead code | `web/src/wallet/logger.ts`, `EthereumShield` |

#### Criterios de Aceptación
- [ ] `web/src/anchor/parsers.ts` eliminated
- [ ] `useIdentityActions.ts` moved to compliance repo
- [ ] `useComplianceActions.ts` moved to compliance repo
- [ ] Web compila sin errores
- [ ] Tests passing

---

### FASE 3 — Mejorar Complejidad Algorítmica (SEMANA 4)

#### Objetivo
Optimizar bucles manuales y estructuras rígidas.

#### Tareas

| # | Tarea | Archivo | Beneficio |
|---|-------|---------|-----------|
| 3.1 | Reemplazar bucles manuales | `reserve-oracle/src/lib.rs` | Más legible, menos bugs |
| 3.2 | Hacer módulos dinámicos | `compliance-aggregator/src/states/token_compliance.rs` | Flexible |
| 3.3 | Usar SPL layouts | `web/src/anchor/` | 800 líneas → 0 |

#### Criterios de Aceptación
- [ ] `reserve-oracle` usa `Array::try_from()`
- [ ] `TokenComplianceAccount` soporta >5 modules
- [ ] Web usa SPL layouts nativos

---

### FASE 4 — Estabilizar Configuración (SEMANA 5)

#### Objetivo
Variables de entorno claras, dependencias estables.

#### Tareas

| # | Tarea | Archivo |
|---|-------|---------|
| 4.1 | Crear .env.example files | `web/.env.example`, `solana-rwa/.env.example` |
| 4.2 | Fijar versiones de dependencias | `web/package.json`, `solana-rwa/package.json` |
| 4.3 | Documentar config variables | README.md |

#### Criterios de Aceptación
- [ ] `.env.example` files documentan todas las variables
- [ ] Deps versions fijas sin ranges
- [ ] README documenta deployment config

---

### FASE 5 — Test Suite y CI (SEMANA 6)

#### Objetivo
Garantizar refactorización no rompe funcionalidad.

#### Tareas

| # | Tarea | Descripción |
|---|-------|-------------|
| 5.1 | Bankrun tests | Replace Mocha tests |
| 5.2 | Compliance validation tests | Test SEC-001 fix |
| 5.3 | Authority check tests | Test SEC-002 fix |
| 5.4 | Token-2022 hook test | Test SEC-003 fix |
| 5.5 | CI pipeline | GitHub Actions < 5 min |

#### Criterios de Aceptación
- [ ] Bankrun tests > 50 tests
- [ ] All security fixes tested
- [ ] CI < 5 min
- [ ] Coverage > 90%

---

### FASE 6 — Documentación y ADRs (SEMANA 7)

#### Objetivo
Documentar arquitectura y decisiones.

#### Tareas

| # | Tarea | Archivo |
|---|-------|---------|
| 6.1 | Actualizar README | `README.md` |
| 6.2 | Create ADR-006 | `docs/architecture/ADR-006-refactoring.md` |
| 6.3 | Update API docs | `docs/api/API_DOCS.md` |
| 6.4 | Create migration guide | `docs/MIGRATION.md` |

---

## 📊 TIMELINE ESTIMADO

| Fase | Semanas | Meticrítico |
|------|---------|-------------|
| 0 | 1 | Cleanup + security |
| 1 | 1 | Critical fixes |
| 2 | 1 | Legacy cleanup |
| 3 | 1 | Optimization |
| 4 | 1 | Config stabilization |
| 5 | 1 | Testing + CI |
| 6 | 1 | Documentation |
| **Total** | **7 semanas** | **All criticals resolved** |

---

## 🛡️ GUARDRAILS (CI Permanent)

### check-boundary.sh

```bash
#!/bin/bash
# Violates RWA/compliance separation

FORBIDDEN_PATTERNS="identity|credential|sanction|aml|pii|vault|circuits|prover"

# Check programs/
if grep -rE "$FORBIDDEN_PATTERNS" programs/; then
    echo "ERROR: RWA programs contain compliance code"
    exit 1
fi

# Check web/src
if grep -rE "$FORBIDDEN_PATTERNS" web/src/; then
    echo "ERROR: Web contains compliance code"
    exit 1
fi

exit 0
```

### Schema Compatibility Test

```typescript
// Tests that shared schema doesn't break
import { ComplianceGateRequest, ComplianceGateResponse } from '@aegis/shared';

test('schema compatibility', async () => {
  const req: ComplianceGateRequest = { /* minimal valid */ };
  const res: ComplianceGateResponse = { /* minimal valid */ };
  
  expect(serialize(req)).to.be.a('string');
  expect(deserialize(res)).to.be.an('object');
});
```

---

## 🎯 VEREDICTO FINAL

### Estado Actual
- **Monolito RWA+compliance** con dead code, secrets, y parsers custom
- **5 problemas críticos de seguridad** que comprometen compliance
- **800+ líneas** de parsers custom que deberían ser SPL
- **Configuración inconsistente** entre archivos

### Estado Esperado Post-Refactor
- **RWA-only**: Token-2022 + asset-registry + backing
- **Compliance-only**: Identity + credentials + screening (en repo separado)
- **Shared schema**: `aegis-shared` para cross-project interface
- **Seguridad**: All criticals resolved, authority checks, real validation

### Riesgos Mitigados
| Riesgo | Mitigación |
|--------|------------|
| Hook no invocable | SEC-003 fix + tests |
| Compliance apageable | SEC-002 fix + authority check |
| Stubs sin validación | SEC-001 fix + CPI real |
| Secrets en repo | SEC-004 + .gitignore |
| Quorum bypass | SEC-005 fix + config respect |

---

**Próximo paso:** Iniciar FASE 0 inmediatamente (semanas 0-1).
