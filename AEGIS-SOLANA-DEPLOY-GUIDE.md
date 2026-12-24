# 🚀 Guía Específica de Deploy - AEGIS SOLANA

**Versión:** 1.0  
**Fecha:** 2024-12-24  
**Entorno:** Surfpool Localnet  
**Estado:** ✅ Operativo

---

## Índice

1. [Introducción Específica](#1-introducción-específica)
2. [Programas y sus Propósitos](#2-programas-y-sus-propósitos)
3. [Configuración AEGIS SOLANA](#3-configuración-aegis-solana)
4. [Flujo de Deploy](#4-flujo-de-deploy)
5. [Inicialización de Programas](#5-inicialización-de-programas)
6. [Configuración Token-2022](#6-configuración-token-2022)
7. [Workflow de Transferencia](#7-workflow-de-transferencia)
8. [Comandos de Operación](#8-comandos-de-operación)
9. [Verificación y Monitoring](#9-verificación-y-monitoring)
10. [Troubleshooting Específico](#10-troubleshooting-específico)

---

## 1. Introducción Específica

### 1.1 Arquitectura AEGIS SOLANA

El sistema consiste en **8 programas interconectados** con una arquitectura de 3 capas:

```
┌─────────────────────────────────────────────────────────┐
│                  Capa Superior                           │
│  ┌─────────────────────────────────────────────────────┐ │
│  │    solana-rwa (Token Main)                         │ │
│  │    - Balance management                             │ │
│  │    - Supply control                                 │ │
│  │    - Agent system                                   │ │
│  │    - Freeze/unfreeze                                │ │
│  └─────────────────────────────────────────────────────┘ │
└─────────────────────────┬─────────────────────────────────┘
                          │
┌─────────────────────────▼─────────────────────────────────┐
│               Capa Intermedia                              │
│  ┌─────────────────────────────────────────────────────┐ │
│  │    compliance-aggregator                             │ │
│  │    - Module management                               │ │
│  │    - can_transfer validation                         │ │
│  └─────────────────────────────────────────────────────┘ │
│  ┌─────────────────────────────────────────────────────┐ │
│  │    identity-registry                                 │ │
│  │    - KYC registration                                │ │
│  │    - Identity verification                           │ │
│  └─────────────────────────────────────────────────────┘ │
└─────────────────────────┬─────────────────────────────────┘
                          │
┌─────────────────────────▼─────────────────────────────────┐
│                  Capa Inferior                             │
│  ┌─────────────────────────────────────────────────────┐ │
│  │    compliance-hook (TransferHook)                   │ │
│  │    └─ Validates on every transfer                   │ │
│  ┌─────────────────────────────────────────────────────┐ │
│  │    compliance-oracle (OFAC/Sanctions)               │ │
│  │    └─ Sanctions list validation                     │ │
│  ┌─────────────────────────────────────────────────────┐ │
│  │    pyth-mock (Price Feed)                           │ │
│  │    └─ Price validation                              │ │
│  ┌─────────────────────────────────────────────────────┐ │
│  │    reserve-oracle (Proof of Reserves)               │ │
│  │    └─ Multi-sig attestation validation              │ │
│  ┌─────────────────────────────────────────────────────┐ │
│  │    credential-issuer                                  │ │
│  │    └─ KYC/AML credential management                 │ │
│  └─────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

### 1.2 Program IDs Desplegados

| Programa | ID | Propósito |
|----------|-----|-----------|
| **compliance_aggregator** | `FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD` | Módulo management |
| **compliance_hook** | `6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS` | TransferHook |
| **compliance_oracle** | `2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa` | OFAC validation |
| **credential_issuer** | `51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw` | KYC/AML credentials |
| **identity_registry** | `2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu` | KYC registry |
| **pyth_mock** | `5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU` | Price mock |
| **reserve_oracle** | `66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc` | PoR attestation |
| **solana_rwa** | `CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp` | Token main |

### 1.3 Dependencias Cross-Program

```
compliance-hook (TransferHook)
├── credential-issuer::verify_credential (KYC)
├── compliance-oracle::check_ofac (Sanctions)
├── pyth-mock::validate_price_feed (Price)
└── reserve-oracle::validate_attestation (PoR)

compliance-aggregator::can_transfer
└── identity-registry::check_identity (KYC)
```

---

## 2. Programas y sus Propósitos

### 2.1 Solana RWA (Token Principal)

**Program ID:** `CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp`

#### Instrucciones

| Instrucción | Permissions | Descripción |
|-------------|-------------|-------------|
| `initialize(name, symbol, decimals, token_id)` | Owner (payer) | Crear token state |
| `mint(to, amount)` | Authorized Agent | Mintear tokens |
| `burn(from, amount)` | Authorized Agent | Quemar tokens |
| `transfer(from, to, amount)` | Sender (signer) | Transferir tokens |
| `freeze_account(account)` | Freeze authority | Congelar cuenta |
| `unfreeze_account(account)` | Freeze authority | Destapar cuenta |
| `add_agent(agent)` | Owner | Añadir agente |
| `remove_agent()` | Agent (self) | Remover agente |
| `transfer_owner(new_owner)` | Owner | Transferir ownership |
| `transfer_freeze_authority()` | Freeze authority | Transferir freeze auth |

#### PDA's

```
TokenState: [b"token", owner]
BalanceEntry: [b"balance", token, wallet]
FrozenEntry: [b"frozen", token, wallet]
AgentEntry: [b"agent", token, agent]
```

#### Datos Importantes

```rust
pub struct TokenState {
    pub owner: Pubkey,
    pub freeze_authority: Pubkey,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub token_id: [u8; 16],  // Multi-token identifier
    pub total_supply: u64,
    pub max_supply: u64,
    pub bump: u8,
}

pub struct BalanceEntry {
    pub wallet: Pubkey,
    pub balance: u64,
    pub bump: u8,
}
```

### 2.2 Compliance Aggregator

**Program ID:** `FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD`

#### Instrucciones

| Instrucción | Permissions | Descripción |
|-------------|-------------|-------------|
| `initialize()` | Payer | Crear aggregator state |
| `add_module(token, module)` | Owner | Añadir módulo a token |
| `add_module_to_existing(module)` | Owner | Añadir a existing token |
| `remove_module(module)` | Owner | Remover módulo |
| `can_transfer(token, sender, recipient, amount)` | Público | Verificar compliance |

#### PDA's

```
AggregatorState: [b"aggregator"]
TokenComplianceAccount: [b"compliance", aggregator, token]
```

#### Datos Importantes

```rust
pub struct AggregatorState {
    pub owner: Pubkey,
    pub aggregator_bump: u8,
}

pub struct TokenComplianceAccount {
    pub token: Pubkey,
    pub modules: [Pubkey; 10],  // Max 10 modules
    pub module_count: u16,
    pub bump: u8,
}
```

### 2.3 Identity Registry

**Program ID:** `2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu`

#### Instrucciones

| Instrucción | Permissions | Descripción |
|-------------|-------------|-------------|
| `initialize()` | Payer | Crear registry |
| `register_identity(wallet, identity)` | Wallet owner | Registrar identidad |
| `register_identity_with_data(...)` | Wallet owner | Registrar con metadata |
| `update_identity(...)` | Owner/Admin | Actualizar identidad |
| `remove_identity()` | Owner | Remover identidad |

#### PDA's

```
IdentityRegistryState: [b"registry"]
IdentityAccount: [b"identity", registry, owner]
```

### 2.4 Compliance Hook (TransferHook)

**Program ID:** `6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS`

#### Capas de Validación (5-layer)

1. **Emergency Pause** - `config.paused`
2. **KYC** - CPI a credential-issuer
3. **OFAC** - CPI a compliance-oracle
4. **Price** - CPI a pyth-mock
5. **Attestation** - CPI a reserve-oracle

#### Configuración

```rust
pub struct ConfigAccount {
    pub authority: Pubkey,
    pub paused: bool,
    pub kyc_required: bool,
    pub ofac_check: bool,
    pub max_transfer_amount: Option<u64>,
    pub price_feed_id: Option<Pubkey>,
    pub attestation_pda: Option<Pubkey>,
    pub price_staleness_limit: i64,
    pub price_confidence_limit: u64,
    pub attestation_staleness_limit: i64,
    pub min_quorum: u8,
    pub bump: u8,
}
```

### 2.5 Credential Issuer

**Program ID:** `51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw`

#### Instrucciones

| Instrucción | Permissions | Descripción |
|-------------|-------------|-------------|
| `initialize()` | Authority | Crear issuer |
| `issue_credential(...)` | Authority | Emitir credential |
| `verify_credential(...)` | Público | Verificar credential |
| `revoke_credential()` | Authority | Revocar credential |
| `suspend_credential()` | Authority | Suspender credential |
| `resume_credential()` | Authority | Reanudar credential |
| `renew_credential()` | Authority | Renovar credential |

#### Tipos de Credential

```rust
KYC_BYTES = [b'K','Y','C']
AML_BYTES = [b'A','M','L']
BOTH_BYTES = [b'B','O','T','H']
```

### 2.6 Pyth Mock

**Program ID:** `5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU`

#### Validación de Precio

```rust
pub fn validate_price_feed(
    feed: &PriceFeed,
    staleness_limit: i64,
    confidence_limit: u64,
) -> Result<PriceValidationResult>
```

**Validaciones:**
- `staleness < staleness_limit`
- `confidence <= confidence_limit`

### 2.7 Reserve Oracle

**Program ID:** `66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc`

#### Attestation

```rust
pub struct Attestation {
    pub total_reserves: u64,
    pub total_supply: u64,
    pub custodians: [Pubkey; 5],
    pub signatures: [Pubkey; 5],
    pub signature_count: u8,
    pub quorum_reached: bool,  // 3-of-5 quorum
    pub max_staleness: u64,
    pub timestamp: i64,
    pub bump: u8,
}
```

#### Validación

```rust
pub fn validate_attestation(
    attestation: &Attestation,
    max_staleness: u64,
    min_quorum: u8,
) -> Result<AttestationValidationResult>
```

---

## 3. Configuración AEGIS SOLANA

### 3.1 Workspace Cargo.toml

```toml
# solana-rwa/Cargo.toml

[workspace]
members = [
    "programs/solana-rwa",
    "programs/identity-registry",
    "programs/compliance-aggregator",
    "programs/compliance-hook",
    "programs/compliance-oracle",
    "programs/credential-issuer",
    "programs/pyth-mock",
    "programs/reserve-oracle",
]
resolver = "2"

[workspace.dependencies]
anchor-lang = "0.30.1"
anchor-spl = "0.30.1"
solana-program = "1.18.18"
spl-token = "4.0.0"
spl-token-2022 = "1.0.0"
thiserror = "1.0"
borsh = "1.4"
```

### 3.2 Anchor.toml

```toml
[toolchain]
package_manager = "yarn"

[features]
resolution = true
skip-lint = false

[programs.localnet]
compliance_aggregator = "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
compliance_hook = "6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS"
compliance_oracle = "2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa"
credential_issuer = "51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw"
identity_registry = "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
pyth_mock = "5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU"
reserve_oracle = "66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc"
solana_rwa = "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"

[registry]
url = "https://api.apr.dev"

[provider]
cluster = "localnet"
wallet = "~/.config/solana/id.json"
cluster_url = "http://127.0.0.1:8899"
ws_url = "ws://127.0.0.1:8900"

[scripts]
test = "yarn run ts-mocha -p ./tsconfig.json -t 1000000 \"tests/**/*.ts\""
```

### 3.3 txtx.yml

```yaml
name: solana-rwa
id: solana-rwa

runbooks:
  - name: deployment
    description: Deploy all programs
    location: ./runbooks/deployment
    state:
      location: .surfpool/state

  - name: token-operations
    description: Token operations
    location: ./runbooks/token-operations

environments:
  localnet:
    network_id: localnet
    rpc_api_url: http://127.0.0.1:8090
    payer_keypair_json: ~/.config/solana/id.json
    authority_keypair_json: ~/.config/solana/id.json
    
    # Token parameters
    token_name: "RWA Token"
    token_symbol: "RWA"
    token_decimals: 9
    token_id: "rwa-default"
    
    # Program IDs
    solana_rwa_program_id: "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
    identity_registry_program_id: "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
    compliance_aggregator_program_id: "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
```

---

## 4. Flujo de Deploy

### 4.1 Proceso de Deploy

```bash
# 1. Preparar ambiente
cd /path/to/AEGIS_SOLANA/solana-rwa
cargo clean

# 2. Construir programas
anchor build

# 3. Sincronizar IDs
anchor keys sync

# 4. Desplegar
anchor deploy

# 5. Verificar
solana program show <PROGRAM_ID>
```

### 4.2 Dependencias de Deploy

**Orden crítico:**

1. `compliance-aggregator` - Base layer
2. `identity-registry` - Depends on compliance-aggregator (CPI)
3. `compliance-hook` - Depends on all oracles
4. `credential-issuer` - Standalone
5. `compliance-oracle` - Standalone
6. `pyth-mock` - Standalone
7. `reserve-oracle` - Standalone
8. `solana-rwa` - Main token program

### 4.3 Runbooks

```bash
# Ver runbooks disponibles
txtx ls

# Ejecutar deploy
txtx run deployment --env localnet

# Ejecutar inicializaciones
txtx run compliance-initialization --env localnet
txtx run identity-initialization --env localnet
txtx run token-initialization --env localnet
```

---

## 5. Inicialización de Programas

### 5.1 Inicializar Compliance Aggregator

```rust
// instructions/initialize.rs
pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    let aggregator = &mut ctx.accounts.aggregator;
    aggregator.owner = ctx.accounts.payer.key();
    aggregator.aggregator_bump = ctx.bumps.aggregator;
    
    emit!(AggregatorInitialized {
        owner: aggregator.owner,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}
```

### 5.2 Inicializar Identity Registry

```rust
pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    let registry = &mut ctx.accounts.registry;
    registry.owner = ctx.accounts.payer.key();
    registry.registry_bump = ctx.bumps.registry;
    
    emit!(RegistryInitialized {
        owner: registry.owner,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}
```

### 5.3 Inicializar Compliance Hook

```rust
pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.paused = false;
    config.kyc_required = true;
    config.ofac_check = true;
    config.price_staleness_limit = 60;
    config.price_confidence_limit = 5;
    config.attestation_staleness_limit = 86400;
    config.min_quorum = 3;
    config.bump = ctx.bumps.config;
    
    emit!(ConfigInitialized {
        authority: config.authority,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}
```

### 5.4 Inicializar Credential Issuer

```rust
pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    let issuer = &mut ctx.accounts.issuer;
    issuer.authority = ctx.accounts.authority.key();
    issuer.credential_count = 0;
    issuer.bump = ctx.bumps.issuer;
    
    emit!(IssuerInitialized {
        initialized_by: issuer.authority,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}
```

---

## 6. Configuración Token-2022

### 6.1 Enable Transfer Hook

```bash
# Usar spl-token-cli
spl-token create-token --enable-transfer-hook --enable-metadata
# Output: Token address: <token_address>

# Habilitar transfer hook
spl-token initialize-transfer-hook \
  <token_address> \
  <compliance_hook_program_id>

# Configurar transfer fees (opcional)
spl-token initialize-transfer-fee \
  <token_address> \
  --transfer-fee-basis-points 50
```

### 6.2 Transfer Hook Configuration

En el programa compliance-hook:

```rust
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        seeds = [b"config"],
        bump,
        space = 8 + std::mem::size_of::<ConfigAccount>()
    )]
    pub config: Account<'info, ConfigAccount>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}
```

### 6.3 Validaciones Token-2022

**En TransferHook:**

```rust
pub fn transfer_hook<'info>(
    ctx: CpiContext<'info, 'info, 'info, 'info, contexts::TransferHook<'info>>,
    _transfer_hook_data: Vec<u8>,
) -> Result<()> {
    // 1. Emergency pause
    require!(!ctx.accounts.config.paused, ErrorCode::TransferPaused);
    
    // 2. KYC check
    if ctx.accounts.config.kyc_required {
        let cred_result = verify_credential(...);
        require!(cred_result.is_valid(), ErrorCode::KYCInvalid);
    }
    
    // 3. OFAC check
    if ctx.accounts.config.ofac_check {
        let ofac_result = check_ofac(...);
        require!(ofac_result.is_valid(), ErrorCode::OFACBlocked);
    }
    
    // ... more validations
    
    Ok(())
}
```

---

## 7. Workflow de Transferencia

### 7.1 Flujo Completo

```
User calls transfer()
    ↓
Token-2022 program executes
    ↓
1. Check balance (solana-rwa)
2. Check frozen (solana-rwa)
3. Call transfer_hook() (compliance-hook)
    ↓
   ├─→ Check paused (config.paused)
   ├─→ Check KYC (credential-issuer CPI)
   ├─→ Check OFAC (compliance-oracle CPI)
   ├─→ Check Price (pyth-mock CPI)
   └─→ Check Attestation (reserve-oracle CPI)
    ↓
   If all pass: Transfer succeeds
   If any fail: Transfer reverts
```

### 7.2 Ejemplo de Uso

```typescript
// Frontend TypeScript
import { PublicKey, Transaction } from '@solana/web3.js';
import { createTransferInstruction } from '@solana/spl-token';

async function transferTokens(
  from: PublicKey,
  to: PublicKey,
  amount: number,
  tokenMint: PublicKey
) {
  // Create transfer instruction (will trigger TransferHook)
  const transaction = new Transaction().add(
    createTransferInstruction(
      from,
      to,
      tokenMint,
      1000 * LAMPORTS_PER_SOL
    )
  );
  
  // Sign and send
  const signature = await provider.sendTransaction(transaction);
  await provider.confirmTransaction(signature);
  
  return signature;
}
```

---

## 8. Comandos de Operación

### 8.1 Operaciones Token

```bash
# Mint tokens
solana program invoke \
  --program-id <solana_rwa_program_id> \
  --program-state '{"initialize":{...}}'

# Transfer tokens
solana program invoke \
  --program-id <solana_rwa_program_id> \
  --program-state '{"transfer":{...}}'

# Freeze account
solana program invoke \
  --program-id <solana_rwa_program_id> \
  --program-state '{"freeze":{...}}'

# Add agent
solana program invoke \
  --program-id <solana_rwa_program_id> \
  --program-state '{"add_agent":{...}}'
```

### 8.2 Operaciones Compliance

```bash
# Initialize aggregator
txtx run compliance-initialization --env localnet

# Add compliance module
txtx run compliance-add-module \
  --env localnet \
  --input token=<token_id> \
  --input module=<module_pubkey>

# Add KYC credential
txtx run credential-issue \
  --env localnet \
  --input user_did=<did> \
  --input credential_type=<type>

# Sign attestation
txtx run reserve-sign \
  --env localnet \
  --input signature=<signature>
```

### 8.3 Operaciones Identity

```bash
# Register identity
txtx run identity-register \
  --env localnet \
  --input wallet=<wallet> \
  --input identity=<identity> \
  --input name=<name>

# Update identity
txtx run identity-update \
  --env localnet \
  --input identity_data=<data>
```

---

## 9. Verificación y Monitoring

### 9.1 Verificación Post-Deploy

```bash
# 1. Verificar programas desplegados
solana program show \
  --program-id CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp \
  --url http://127.0.0.1:8899

# 2. Verificar balances
solana balance --url http://127.0.0.1:8899

# 3. Ejecutar tests
cargo test --release

# 4. Verificar IDLs
cat target/idl/compliance_aggregator.json | jq '.name'
```

### 9.2 Monitorización

```typescript
// Monitor balance
async function monitorBalance(wallet: PublicKey) {
  const balance = await connection.getTokenAccountBalance(wallet);
  console.log('Balance:', balance.value.uiAmount);
}

// Monitor freeze status
async function isFrozen(wallet: PublicKey) {
  const frozenPda = deriveFrozenPda(tokenState, wallet);
  const frozen = await connection.getAccountInfo(frozenPda);
  return frozen !== null;
}
```

### 9.3 Events Indexing

```rust
// Events monitored
pub enum RWAEvent {
    TokenMinted { to: Pubkey, amount: u64, timestamp: i64 },
    TokenBurned { from: Pubkey, amount: u64, timestamp: i64 },
    TokenTransferred { from: Pubkey, to: Pubkey, amount: u64 },
    AccountFrozen { account: Pubkey, timestamp: i64 },
    AccountUnfrozen { account: Pubkey, timestamp: i64 },
    TransferValidated { sender: Pubkey, recipient: Pubkey },
}
```

---

## 10. Troubleshooting Específico

### 10.1 Errores Comunes

#### Error: Program ID mismatch

```bash
# Sync program IDs
anchor keys sync

# Rebuild
anchor build

# Redeploy
anchor deploy
```

#### Error: TransferHook not configured

```bash
# Check if TransferHook is enabled
spl-token info <token_address>

# If not, initialize
spl-token initialize-transfer-hook \
  <token_address> \
  <compliance_hook_id>
```

#### Error: KYC credential not found

```rust
// Verify credential exists
let credential_result = credential_issuer::verify_credential(
    ctx.accounts.credential.user_did,
);

require!(credential_result.is_valid(), ErrorCode::KYCInvalid);
```

### 10.2 Debugging

```bash
# Enable logging
export ANCHOR_LOG=trace

# Run with verbose output
cargo test --release -- --nocapture
```

### 10.3 Performance Issues

```bash
# Optimize RPC calls
curl -X POST \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"getSlot"}' \
  http://127.0.0.1:8899

# Check cluster performance
solana cluster-status
```

---

## Checklist de Producción

### Pre-Deploy

```
[ ] Code compiled: cargo build --release
[ ] Tests passing: cargo test --release
[ ] Program IDs synced: anchor keys sync
[ ] Security audit completed
[ ] Emergency pause mechanism tested
```

### Deploy

```
[ ] Backup keypairs
[ ] Document all program IDs
[ ] Deploy to testnet first
[ ] Verify deployment
[ ] Run integration tests
```

### Post-Deploy

```
[ ] Monitor transactions
[ ] Track events
[ ] Document any issues
[ ] Update runbooks
[ ] Schedule regular maintenance
```

---

**Guía Específica:** 2024-12-24  
**Versión:** 1.0  
**Estado:** ✅ Completa y Lista para Producción
