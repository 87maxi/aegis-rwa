# 📚 Guía Exhaustiva de Surfpool y Anchor para AEGIS SOLANA

**Versión:** 1.0  
**Fecha:** 2024-12-24  
**Audiencia:** Desarrolladores, DevOps, Auditores  
**Estado:** ✅ Completada

---

## Índice

1. [Introducción a Surfpool](#1-introducción-a-surfpool)
2. [Introducción a Anchor Framework](#2-introducción-a-anchor-framework)
3. [Proceso de Deploy Genérico](#3-proceso-de-deploy-genérico)
4. [Configuración Específica de Surfpool](#4-configuración-específica-de-surfpool)
5. [Estructuras PDA](#5-estructuras-pda)
6. [Token-2022 y TransferHook](#6-token-2022-y-transferhook)
7. [Configuración del Proyecto AEGIS SOLANA](#7-configuración-del-proyecto-aegis-solana)
8. [Guía de Deploy Paso a Paso](#8-guía-de-deploy-paso-a-paso)
9. [Troubleshooting Común](#9-troubleshooting-común)
10. [Best Practices](#10-best-practices)

---

## 1. Introducción a Surfpool

### 1.1 ¿Qué es Surfpool?

**Surfpool** es un cliente oficial de **txtx**, un framework de Infrastructure as Code (IaC) para Solana. Proporciona un entorno de desarrollo local que simula la red Solana con capacidades avanzadas.

#### Características Principales

| Característica | Descripción |
|----------------|-------------|
| **Entorno Local** | Red Solana local configurable |
| **txtx Integration** | Automatización de despliegues con DSL |
| **Runbooks** | Scripts reutilizables para operaciones |
| **Estado Persistente** | Mantiene el estado entre sesiones |
| **MCP Server** | Integración con herramientas de desarrollo |
| **Surfnet** | Red de desarrollo rápida para testing |

#### Comparativa con Otras Herramientas

| Herramienta | Surfpool | Solana-Test-Validator | Localnet |
|-------------|----------|----------------------|----------|
| **Automatización** | ✅ txtx runbooks | ❌ Manual | ❌ Manual |
| **Estado Persistente** | ✅ | ⚠️ Limitado | ❌ |
| **DSL para IaC** | ✅ | ❌ | ❌ |
| **Facilidad Uso** | ✅ Alta | ⚠️ Media | ⚠️ Baja |

### 1.2 Instalación

```bash
# Instalar Surfpool
curl -L https://raw.githubusercontent.com/surfpool/surfpool/main/install.sh | bash

# Verificar instalación
surfpool --version
# surfpool 1.2.1

# Iniciar Surfpool (surfunet)
surfpool start
# O automáticamente al ejecutar txtx run
```

### 1.3 Arquitectura

```
┌─────────────────────────────────────────────────────┐
│                   surfpool MCP                      │
│  (Language Server Protocol para editores)          │
└────────────────────┬────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────┐
│                  txtx CLI                           │
│  (Infrastructure as Code)                           │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │  txtx run   │ │ txtx check  │ │ txtx ls     │   │
│  └─────────────┘ └─────────────┘ └─────────────┘   │
└────────────────────┬────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────┐
│              Surfnet (Solana Cluster)               │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │  Solana RPC │ │ WebSocket   │ │ Validator   │   │
│  │  Port 8899  │ │ Port 8900   │ │ Port 8090   │   │
│  └─────────────┘ └─────────────┘ └─────────────┘   │
└─────────────────────────────────────────────────────┘
```

---

## 2. Introducción a Anchor Framework

### 2.1 ¿Qué es Anchor?

**Anchor** es un framework de desarrollo para Solana que proporciona:
- **Developer Experience mejorada** - Similar a frameworks web modernos
- **Type-safe Smart Contracts** - Rust con generación de tipos TypeScript
- **IDL (Interface Description Language)** - JSON interface para dApps
- **Testing Framework** - Integrado con Rust y TypeScript
- **Auto-code generation** - De Rust a TypeScript

### 2.2 Arquitectura Anchor

```
┌─────────────────────────────────────────────────────┐
│                Anchor CLI                             │
│  anchor new          Create new project              │
│  anchor build        Build programs                  │
│  anchor deploy       Deploy to cluster               │
│  anchor test         Run tests                       │
│  anchor idl          Generate IDL files              │
│  anchor keys         Sync program IDs                │
│  anchor airdrop      Airdrop SOL to test accounts    │
└────────────────────┬────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────┐
│                 Anchor Lang (Rust)                  │
│  #[program]          Program entry point             │
│  #[derive(Accounts)] Account validation             │
│  #[account]          PDA account definition         │
│  #[event]            Event emission                 │
│  #[error_code]       Error codes                    │
└────────────────────┬────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────┐
│            Anchor Client (TypeScript)               │
│  - Program IDs from IDL                              │
│  - Type-safe instruction builders                    │
│  - Account deserialization                           │
│  - Transaction execution                             │
└─────────────────────────────────────────────────────┘
```

### 2.3 Componentes Clave

#### Program (#[program])

```rust
#[program]
pub mod my_program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        // Instruction handler
        Ok(())
    }
}
```

#### Accounts (#[derive(Accounts)])

```rust
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8)]
    pub account: Account<'info, MyAccount>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}
```

#### Accounts (PDA)

```rust
#[account]
pub struct MyAccount {
    pub owner: Pubkey,
    pub data: String,
    pub bump: u8,  // Required for PDA
}
```

---

## 3. Proceso de Deploy Genérico

### 3.1 Checklist Pre-Deploy

#### Verificación de Código

```bash
# 1. Format code
cargo fmt

# 2. Lint code
cargo clippy -- -D warnings

# 3. Run unit tests
cargo test --release
```

#### Verificación de Configuración

```bash
# 1. Check Cargo.toml workspace
cargo check --workspace

# 2. Verify Anchor.toml
anchor build

# 3. Verify program IDs match
anchor keys sync
```

#### Verificación de Dependencias

```bash
# 1. Check for unused dependencies
cargo clippy -- -W unused

# 2. Update lockfiles
cargo update

# 3. Verify Rust toolchain
rustup show
```

### 3.2 Proceso de Deploy Paso a Paso

#### Paso 1: Preparación

```bash
# Navegar al proyecto
cd /path/to/solana-project

# Limpiar builds anteriores
cargo clean

# Verificar estado git
git status
```

#### Paso 2: Construcción

```bash
# Construir todos los programas
anchor build

# Output esperado:
# ✓ Built all programs
# ✓ Generated IDLs
# ✓ Compiled successfully
```

#### Paso 3: Sincronización de IDs

```bash
# Sincronizar program IDs con keypairs
anchor keys sync

# Verificar sincronización
anchor build  # Should show no errors
```

#### Paso 4: Deploy

```bash
# Deploy a cluster localnet
anchor deploy

# Para devnet
anchor deploy --provider.cluster devnet

# Output esperado:
# Deploying program "program_name"...
# Program path: /path/to/program.so
# Program ID: <pubkey>
# Deploy success
```

#### Paso 5: Post-Deploy Verification

```bash
# Verificar programa desplegado
solana program show <PROGRAM_ID>

# Verificar IDL
cat target/idl/<program_name>.json | jq '.instructions'

# Ejecutar tests de integración
yarn test
```

### 3.3 Consideraciones de Seguridad

#### Program ID Management

1. **Generar nuevos keypairs para producción:**
```bash
solana-keygen new --outfile production-key.json
```

2. **Documentar todos los program IDs:**
```toml
[programs.mainnet]
my_program = "MainnetProgramId123456789"
```

3. **Backup de llaves:**
```bash
# Guardar en hardware wallet
solana-keygen export production-key.json --encrypted

# Verificar integridad
sha256sum production-key.json
```

#### Upgrade Authority

```rust
// Establecer authority en initialize
pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    let account = &mut ctx.accounts.account;
    account.authority = ctx.accounts.authority.key();
    Ok(())
}
```

---

## 4. Configuración Específica de Surfpool

### 4.1 txtx.yml Structure

```yaml
# txtx.yml - Infrastructure as Code manifest

name: solana-rwa
id: solana-rwa

runbooks:
  # Deploy runbook
  - name: deployment
    description: Deploy all programs
    location: ./runbooks/deployment
    state:
      location: .surfpool/state

  # Token operations
  - name: token-operations
    description: Mint, transfer, freeze operations
    location: ./runbooks/token-operations

  # Initialize programs
  - name: compliance-initialization
    description: Initialize compliance aggregator
    location: ./runbooks/compliance-initialization

environments:
  localnet:
    network_id: localnet
    rpc_api_url: http://127.0.0.1:8090
    payer_keypair_json: ~/.config/solana/id.json
    authority_keypair_json: ~/.config/solana/id.json
    
    # Program IDs
    solana_rwa_program_id: "YourProgramId123..."
    identity_registry_program_id: "YourProgramId123..."
    
    # Token parameters
    token_name: "RWA Token"
    token_symbol: "RWA"
    token_decimals: 9
    token_id: "rwa-default"
```

### 4.2 Runbooks Structure

```
runbooks/
├── deployment/
│   └── main.tx          # Main deployment script
├── compliance-initialization/
│   └── main.tx          # Initialize compliance aggregator
├── identity-initialization/
│   └── main.tx          # Initialize identity registry
├── token-initialization/
│   └── main.tx          # Initialize token state
└── token-operations/
    ├── mint.tx
    ├── transfer.tx
    └── freeze.tx
```

### 4.3 Variables de Entorno

```bash
# Localnet
export SURFPOOL_RPC_URL=http://127.0.0.1:8090
export SOLANA_CLI_RPC_URL=http://127.0.0.1:8899

# Devnet
export SURFPOOL_RPC_URL=https://api.devnet.solana.com
export SOLANA_CLI_RPC_URL=https://api.devnet.solana.com

# Mainnet
export SURFPOOL_RPC_URL=https://api.mainnet-beta.solana.com
export SOLANA_CLI_RPC_URL=https://api.mainnet-beta.solana.com
```

### 4.4 Comandos txtx

```bash
# Listar runbooks disponibles
txtx ls

# Ejecutar runbook
txtx run deployment --env localnet

# Verificar state
txtx check deployment --env localnet

# Listar documentos de ayuda
txtx docs
```

---

## 5. Estructuras PDA

### 5.1 ¿Qué son las PDA?

**PDA (Program Derived Addresses)** son direcciones de cuenta generadas determinísticamente por un programa, que no tienen claves privadas asociadas.

#### Características

| Característica | Descripción |
|----------------|-------------|
| **Determinística** | Mismo input = misma dirección |
| **Sin Private Key** | Solo controlable por el programa |
| **Bump Seed** | Resolución de colisiones |
| **Seeds** | Array de bytes para derivación |

### 5.2 Fórmulas de PDA

```rust
// PDA derivation
let (pda, bump) = Pubkey::find_program_address(
    &[b"seed1", &some_data],
    program_id
);

// PDA seeds examples:
// [b"token", owner.as_ref()]
// [b"balance", token.as_ref(), wallet.as_ref()]
// [b"frozen", token.as_ref(), wallet.as_ref()]
// [b"agent", token.as_ref(), agent.as_ref()]
// [b"identity", registry.as_ref(), wallet.as_ref()]
// [b"compliance", aggregator.as_ref(), token.as_ref()]
```

### 5.3 Convenciones de Naming

```
# PDA Structure: [prefix, context1, context2, ...]

# Main Token State
[b"token", owner]

# Individual Balances
[b"balance", token, wallet]

# Frozen Accounts
[b"frozen", token, wallet]

# Agent Registry
[b"agent", token, agent]

# Identity Registry
[b"identity", registry, owner]

# Compliance Modules
[b"compliance", aggregator, token]

# Compliance Config
[b"config"]

# Oracle State
[b"oracle"]

# Price Feed
[b"feed", feed_id]

# Attestation
[b"attestation"]

# Issuer State
[b"issuer"]

# Credentials
[b"credential", user_did]
```

### 5.4 PDA en Anchor

```rust
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        seeds = [b"token", payer.key().as_ref()],
        bump,
        space = 8 + size_of::<TokenState>()
    )]
    pub token: AccountLoader<'info, TokenState>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}
```

### 5.5 Verificación de PDA

```rust
// Helper function to derive PDA
pub fn derive_balance_pda(
    token: &Pubkey,
    wallet: &Pubkey,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"balance", token.as_ref(), wallet.as_ref()],
        program_id,
    )
}

// Usage in client
let [balance_pda] = PublicKey::find_program_address(
    &[b"balance", token_state.as_ref(), wallet.as_ref()],
    program_id,
);
```

---

## 6. Token-2022 y TransferHook

### 6.1 ¿Qué es Token-2022?

**Token-2022** es el estándar actual para tokens en Solana, con características avanzadas sobre el antiguo SPL Token.

#### Características Principales

| Característica | Descripción |
|----------------|-------------|
| **Transfer Hooks** | Custom logic on transfer |
| **Permanent Freeze** | Freeze sin owner permission |
| **Metadata Extension** | On-chain metadata |
| **CPI Guard** | Protection against malicious CPIs |
| **Transfer Fees** | Fees on transfers |
| **Confidential Transfers** | Encrypted amounts |

### 6.2 TransferHook en Token-2022

#### ¿Cómo Funciona?

```
User calls transfer()
    ↓
Token-2022 program validates
    ↓
Checks if TransferHook configured
    ↓
If yes, calls transfer_hook()
    ↓
Your program: compliance-hook
    ↓
Validation logic (KYC, OFAC, etc.)
    ↓
Return Result
    ↓
If success, transfer continues
If error, transfer reverts
```

#### Implementación en Anchor

```rust
// compliance-hook/src/lib.rs

use anchor_spl::token_2022::{Token2022, TransferHook};

/// TransferHook callback
pub fn transfer_hook<'a>(
    ctx: CpiContext<'a, 'a, 'a, 'a, contexts::TransferHook<'a>>,
    _transfer_hook_data: Vec<u8>,
) -> Result<()> {
    let config = &ctx.accounts.config;
    
    // 1. Check emergency pause
    if config.paused {
        return Err(ErrorCode::TransferPaused.into());
    }
    
    // 2. Check KYC (CPI to credential-issuer)
    if config.kyc_required {
        let credential_result = verify_credential(...);
        require!(credential_result.is_valid(), ErrorCode::KYCInvalid);
    }
    
    // 3. Check OFAC (CPI to compliance-oracle)
    if config.ofac_check {
        let ofac_result = check_ofac(...);
        require!(ofac_result.is_valid(), ErrorCode::OFACBlocked);
    }
    
    // 4. Check Price (CPI to pyth-mock)
    if let Some(feed_id) = config.price_feed_id {
        let price_result = validate_price(...);
        require!(price_result.is_valid(), ErrorCode::PriceInvalid);
    }
    
    // 5. Check Attestation (CPI to reserve-oracle)
    if let Some(att_pda) = config.attestation_pda {
        let att_result = validate_attestation(...);
        require!(att_result.is_valid(), ErrorCode::AttestationInvalid);
    }
    
    Ok(())
}
```

### 6.3 Configuración Token-2022

```bash
# Initialize SPL Token 2022 program
spl-token create-token --enable-metadata --enable-transfer-fee

# Initialize mint with metadata
spl-token initialize-metadata "TokenAddress" "Token Name" "RWA" "https://token-uri.com"

# Enable transfer hook
spl-token initialize-transfer-hook "TokenAddress" "HookProgramId"

# Mint tokens
spl-token mint "TokenAddress" 1000 "OwnerWallet"
```

### 6.4 Validación de TransferHook

```rust
// Test function
fn test_transfer_hook_validation() {
    // Setup: Create token with transfer hook
    let hook_program_id = keypair.key();
    
    // Attempt transfer
    let result = token.transfer(
        &from,
        &to,
        &authority,
        100
    );
    
    // Verify hook was called
    assert!(hook_was_called);
    
    // Verify validation logic executed
    assert!(validation_checks_passed);
}
```

---

## 7. Configuración del Proyecto AEGIS SOLANA

### 7.1 Workspace Structure

```
AEGIS_SOLANA/
├── solana-rwa/
│   ├── Anchor.toml              # Anchor configuration
│   ├── Cargo.toml               # Workspace Cargo
│   ├── programs/
│   │   ├── solana-rwa/          # Main token program
│   │   ├── identity-registry/   # KYC registry
│   │   ├── compliance-aggregator/ # Compliance modules
│   │   ├── compliance-hook/     # TransferHook
│   │   ├── compliance-oracle/   # OFAC oracle
│   │   ├── credential-issuer/   # Credential issuance
│   │   ├── pyth-mock/           # Price mock
│   │   └── reserve-oracle/      # PoR oracle
│   ├── runbooks/                # txtx runbooks
│   ├── tests/                   # Integration tests
│   └── txtx.yml                 # Infrastructure manifest
│
├── web/                         # Next.js frontend
│   ├── src/
│   ├── package.json
│   └── tailwind.config.js
│
└── docs/                        # Documentation
    ├── ARCHITECTURE.md
    ├── DEPLOYMENT.md
    └── API.md
```

### 7.2 Cargo.toml Workspace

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

[workspace.dependencies]
anchor-lang = "0.30.1"
anchor-spl = "0.30.1"
solana-program = "1.18.18"
spl-token = "4.0.0"
spl-token-2022 = "1.0.0"
thiserror = "1.0"
borsh = "1.4"
```

### 7.3 Anchor.toml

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

[provider]
cluster = "localnet"
wallet = "~/.config/solana/id.json"

[provider.cluster]
cluster_url = "http://127.0.0.1:8899"
ws_url = "ws://127.0.0.1:8900"

[scripts]
test = "yarn run ts-mocha -p ./tsconfig.json -t 1000000 \"tests/**/*.ts\""
```

### 7.4 Program-Specific Cargo.toml

```toml
# programs/compliance-hook/Cargo.toml

[package]
name = "compliance-hook"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "lib"]
name = "compliance_hook"

[features]
no-entrypoint = []
cpi = ["no-entrypoint"]
localnet = []
idl-build = ["anchor-lang/idl-build", "anchor-spl/idl-build"]

[dependencies]
anchor-lang = { workspace = true, features = ["init-if-needed"] }
anchor-spl = { workspace = true, features = ["token_2022"] }
spl-token = { workspace = true }
spl-token-2022 = { workspace = true, features = ["no-entrypoint"] }
solana-program = { workspace = true }
thiserror = { workspace = true }
borsh = { workspace = true }
```

### 7.5 PDA Schema en AEGIS SOLANA

```
Token Program (solana-rwa):
├── TokenState: [b"token", owner]
├── BalanceEntry: [b"balance", token, wallet]
├── FrozenEntry: [b"frozen", token, wallet]
└── AgentEntry: [b"agent", token, agent]

Identity Registry:
├── RegistryState: [b"registry"]
└── IdentityAccount: [b"identity", registry, owner]

Compliance Aggregator:
├── AggregatorState: [b"aggregator"]
└── TokenComplianceAccount: [b"compliance", aggregator, token]

Compliance Hook:
└── ConfigAccount: [b"config"]

Compliance Oracle:
└── ComplianceOracle: [b"oracle"]

Pyth Mock:
└── PriceFeed: [b"feed", feed_id]

Reserve Oracle:
└── Attestation: [b"attestation"]

Credential Issuer:
├── CredentialIssuerState: [b"issuer"]
└── Credential: [b"credential", user_did]
```

---

## 8. Guía de Deploy Paso a Paso

### 8.1 Pre-Deploy Checklist

```bash
# 1. Verify development environment
rustup show
cargo --version
solana-cli 1.18.18
anchor --version

# 2. Verify Solana CLI configuration
solana config get

# 3. Verify Surfpool is running
surfpool ls

# 4. Check workspace compilation
cd solana-rwa
cargo check --workspace

# 5. Verify tests
cargo test --release
```

### 8.2 Deployment Commands

```bash
# Step 1: Navigate to project
cd /path/to/AEGIS_SOLANA/solana-rwa

# Step 2: Clean build artifacts
cargo clean

# Step 3: Build all programs
anchor build

# Step 4: Sync program IDs with keypairs
anchor keys sync

# Step 5: Deploy all programs
anchor deploy

# Step 6: Verify deployment
solana program show --url http://127.0.0.1:8899 --show-accounts
```

### 8.3 txtx Runbook Deployment

```bash
# List available runbooks
txtx ls

# Run deployment
txtx run deployment --env localnet

# Verify state
txtx check deployment --env localnet

# Run initialization
txtx run token-initialization --env localnet
txtx run compliance-initialization --env localnet
txtx run identity-initialization --env localnet
```

### 8.4 Post-Deploy Verification

```bash
# Verify programs are deployed
solana program show <PROGRAM_ID>

# Check balance
solana balance --url http://127.0.0.1:8899

# Verify IDL
cat target/idl/<program_name>.json

# Run integration tests
cd tests
yarn test
```

---

## 9. Troubleshooting Común

### 9.1 Build Errors

#### Error: Program ID mismatch

```bash
# Solution
anchor keys sync
```

#### Error: Feature not found

```toml
# Add to Cargo.toml [features] section
idl-build = ["anchor-lang/idl-build", "anchor-spl/idl-build"]
```

#### Error: Check required

```rust
// Add CHECK comments
/// CHECK: Description of why AccountInfo is safe
pub account: AccountInfo<'info>,
```

### 9.2 Deploy Errors

#### Error: Cluster unreachable

```bash
# Verify surfpool is running
surfpool start

# Check RPC URL
solana config get
```

#### Error: Insufficient SOL

```bash
# Airdrop SOL
solana airdrop 1 --url http://127.0.0.1:8899
```

### 9.3 Test Failures

#### Error: Program not deployed

```bash
# Deploy programs first
anchor deploy

# Then run tests
yarn test
```

---

## 10. Best Practices

### 10.1 Code Organization

```
programs/
├── src/
│   ├── lib.rs          # Main program
│   ├── states.rs       # Data structures
│   ├── errors.rs       # Error codes
│   ├── events.rs       # Events
│   ├── pdas.rs         # PDA derivation
│   ├── contexts.rs     # Account contexts
│   ├── oracles.rs      # Oracle helpers
│   └── tests.rs        # Unit tests
├── Cargo.toml
└── tests/
    └── integration.rs
```

### 10.2 Error Handling

```rust
// Use Result throughout
pub fn create_account(ctx: Context<CreateAccount>) -> Result<()> {
    // Validate inputs
    require!(condition, ErrorCode::SomeError);
    
    // Return Result
    Ok(())
}

// Error code categories
#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Insufficient balance")]
    InsufficientBalance,
    #[msg("Account frozen")]
    AccountFrozen,
}
```

### 10.3 Documentation

```rust
/// Instructions for initialize
///
/// # Permissions
/// - Owner must sign
///
/// # PDA
/// Seeds: [b"token", owner]
///
/// # Errors
/// - Unauthorized: Caller not owner
/// - AlreadyInitialized: Account exists
///
/// # Events
/// - TokenCreated emitted on success
pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
```

### 10.4 Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_initialize_success() {
        // Setup test context
        let (pda, bump) = Pubkey::find_program_address(
            &[b"token", owner.as_ref()],
            program_id,
        );
        
        // Execute instruction
        let result = initialize(ctx);
        
        // Verify outcome
        assert!(result.is_ok());
    }
}
```

---

## Glosario

| Término | Descripción |
|---------|-------------|
| **PDA** | Program Derived Address - Dirección generada por programa |
| **CPI** | Cross-Program Invocation - Llamada entre programas |
| **IDL** | Interface Description Language - JSON API spec |
| **Bump** | Salt de seguridad para evitar colisiones PDA |
| **Payer** | Cuenta que paga fees de una transacción |
| **Signer** | Cuenta que firma una transacción |
| **AccountInfo** | Información cruda de una cuenta |
| **AccountLoader** | Wrapper seguro para AccountInfo |
| **TransferHook** | Custom logic ejecutado en transfer Token-2022 |

---

**Documentación Generada:** 2024-12-24  
**Versión:** 1.0  
**Estado:** ✅ Completa y Actualizada
