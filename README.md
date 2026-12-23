# AEGIS SOLANA

Solana RWA Token Platform with integrated regulatory compliance and **multi-token support**. Built with Anchor Framework (Rust) for smart contracts and Next.js for web interface. Allows creating, managing and transferring multiple security tokens from the same wallet with KYC/AML controls, transfer restrictions and extensible compliance modules.

---

## 🌟 Multi-Token Highlights

**Each wallet can now create and manage multiple differentiated tokens by `token_id`:**

- **PDA Seeds**: `[b"token", owner, token_id]` - allows unique TokenState PDA per wallet+token_id combination
- **token_id**: 16-byte identifier (alphanumeric, hyphens and underscores) that differentiates tokens from same owner
- **Management**: `/manage` page includes selector to switch between wallet tokens
- **Compatibility**: All balances, agents and freeze states derived dynamically from selected TokenState

---

## 🎯 Key Features

### Smart Contracts (Rust + Anchor)

Three coordinated programs implementing a complete RWA token ecosystem with regulatory compliance:

| Program | Description | Localnet ID |
|---------|-------------|-------------|
| **solana-rwa** | Main tokenization program with balance management, supply, authorized agents and account freezing | `2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX` |
| **identity-registry** | On-chain identity registry with profile data (name, symbol, metadata) | `5SeHm9i7CcgHqF9UBYBtGbzqf3F3FWFETQF8AxfU2Rce` |
| **compliance-aggregator** | Modular compliance rules engine validating transfers against multiple modules | `7cURjJvyf3oe6JsuVxS9EiVHKNauiFJ7Gao3THzZSnpb` |

#### solana-rwa - Main Token Program

Manages complete token lifecycle with **PDA (Program Derived Addresses)** based architecture for balances and freeze states:

| Instruction | Required Permissions | Description |
|-------------|---------------------|-------------|
| `initialize(name, symbol, decimals, token_id)` | Owner (payer) | Creates TokenState PDA with token parameters. Seeds: `[b"token", owner, token_id]`. Sets caller as owner and freeze_authority |
| `mint(to, amount)` | Authorized Agent | Mints new tokens up to MAX_SUPPLY limit. Updates recipient balance PDA and total_supply |
| `burn(from, amount)` | Authorized Agent | Destroys tokens from specific balance. Reduces total_supply proportionally |
| `transfer(from, to, amount)` | Sender (signer) | Transfers tokens between balance PDAs. Validates sufficient balance and rejects zero amounts |
| `freeze_account(account)` | Freeze authority | Creates frozen_accounts PDA entry that blocks transfers from target account |
| `unfreeze_account(account)` | Freeze authority | Removes freeze entry, restores transfer capacity |
| `add_agent(agent)` | Owner | Adds new authorized agent to token list. Agents can mint and burn |
| `remove_agent()` | Agent (self) | Allows agent to resign. Only the agent itself can invoke |
| `transfer_owner(new_owner)` | Owner | Transfers token ownership. New owner inherits all admin permissions |
| `transfer_freeze_authority(new_authority)` | Freeze authority | Transfers freeze authority. Separated from owner for delegated governance |
| `get_supply_info()` | Public | Returns SupplyInfo with total_supply, max_supply and remaining_supply without state modification |

**Data Model:**
- **TokenState** (PDA `[b"token", owner, token_id]`): Main state with owner, freeze_authority, name, symbol, decimals, **token_id**, total_supply and bump (136 bytes)
- **BalanceEntry** (PDA per wallet): Individual balance derived from `[b"balance", token, wallet]`
- **FrozenEntry** (PDA per wallet): Freeze state derived from `[b"frozen", token, wallet]`
- **AgentEntry** (PDA per agent): Agent registry derived from `[b"agent", token, agent]`

#### identity-registry - Identity Registry

On-chain registry system associating wallet addresses with verified identities, including complete profile data:

| Instruction | Required Permissions | Description |
|-------------|---------------------|-------------|
| `initialize()` | Payer | Creates RegistryState PDA with owner as administrator |
| `register_identity(wallet, identity)` | Wallet owner (signer) | Registers identity Pubkey-Pubkey for wallet. Validates wallet == owner |
| `register_identity_with_data(wallet, name, symbol, identity_data, metadata_uri)` | Wallet owner (signer) | Registers identity with complete profile data. Validates string lengths against MAX_* constants |
| `update_identity(name, symbol, identity_data, metadata_uri)` | Identity owner or registry admin | Updates profile data of existing identity |
| `remove_identity()` | Identity owner | Closes IdentityAccount PDA and returns rent SOL to owner |

**Security validations:**
- **WalletMismatch**: Registered wallet must match signer
- **StringTooLong**: All text fields validated against limits (name: 32, symbol: 10, identity_data: 64, metadata_uri: 128)
- **AlreadyRegistered / NotRegistered**: Prevents duplicate registrations and operations on non-existent identities

**Data Model:**
- **IdentityRegistryState** (PDA `[b"registry"]`): Global state with owner and registry_bump
- **IdentityAccount** (PDA `[b"identity", registry, owner]`): Complete profile with wallet, identity, name, symbol, identity_data, metadata_uri

#### compliance-aggregator - Compliance Aggregator

Modular rules engine that allows associating multiple validation modules to each token and verifying transfers:

| Instruction | Required Permissions | Description |
|-------------|---------------------|-------------|
| `initialize()` | Payer | Creates AggregatorState PDA with owner as administrator |
| `add_module(token, module)` | Owner | Creates new TokenComplianceAccount PDA for token with first module |
| `add_module_to_existing(module)` | Owner | Adds module to existing TokenComplianceAccount. Validates duplicates |
| `remove_module(module)` | Owner | Removes module from list. Uses swap-and-pop for efficiency |
| `can_transfer(token, sender, recipient, amount)` | Public | Evaluates if transfer complies with all active modules. Returns ComplianceCheckResult |
| `get_state()` | Public | Returns AggregatorState with owner and bump |
| `get_module_count()` | Public | Returns active module count for token |
| `get_modules()` | Public | Returns complete list of module Pubkey for token |

**Data Model:**
- **AggregatorState** (PDA `[b"aggregator"]`): Global state with owner and aggregator_bump
- **TokenComplianceAccount** (PDA `[b"token_compliance", aggregator, token]`): Associated modules with token, module_count and modules array (max 10)

### Web Application (Next.js + Solana Web3)

Complete interface for RWA token management with Solana wallet connection:

| Page | Functionality |
|------|---------------|
| **/** (Home) | Landing page with platform overview, features and navigation to Deploy/Manage |
| **/deploy** | Token deployment form with parameter validation (name, symbol, decimals, **token_id**) and wallet connection |
| **/manage** | Complete management dashboard with **multi-token selector**: transfers, mint/burn, freeze/unfreeze, agent management, ownership transfer, compliance modules and identity registration |

**Wallet Components:**
- **WalletProvider**: Global context with connection management, disconnection and transaction signing
- **WalletConnect**: Supported wallet selector (Phantom, Solflare, Ledger, Trezor, Coinbase)
- **NetworkStatus**: Real-time connection status indicator and current slot
- **NotificationContainer**: Notification system for transaction results

**Custom Hooks:**
- **useTokenActions**: Token program operations (initialize, mint, burn, transfer, freeze, agents, ownership)
- **useComplianceActions**: Compliance-aggregator operations (initialize, add/remove modules, can_transfer)
- **useIdentityActions**: Identity-registry operations (initialize, register, update, remove)
- **useSolanaConnection**: RPC connection management with retry and network detection
- **useWalletManager**: Unified wallet selection and connection management

---

## 📁 Project Structure

```
rwa/
├── solana-rwa/                  # Solana Smart Contracts (Anchor)
│   ├── programs/                # Rust programs
│   │   ├── solana-rwa/          # Main token (balances, supply, agents, freeze)
│   │   │   ├── src/lib.rs       # Instructions: initialize, mint, burn, transfer, freeze, agents
│   │   │   ├── src/states/      # TokenState, BalanceEntry, FrozenEntry, AgentEntry
│   │   │   ├── src/events/      # TokensMinted, TokensBurned, TokensTransferred, etc.
│   │   │   ├── src/errors/      # ErrorCode enum (Unauthorized, InsufficientBalance, etc.)
│   │   │   └── src/tests/       # 28 unit tests (states, pdas, errors, events, edge_cases)
│   │   ├── identity-registry/   # KYC identity registry
│   │   │   ├── src/lib.rs       # Instructions: initialize, register, update, remove
│   │   │   ├── src/states/      # IdentityRegistryState, IdentityAccount
│   │   │   ├── src/constants.rs # String limits (MAX_NAME=32, MAX_SYMBOL=10, etc.)
│   │   │   └── src/tests/       # 18 unit tests (accounts, constants, errors, events, pdas)
│   │   └── compliance-aggregator # Compliance rules engine
│   │       ├── src/lib.rs       # Instructions: initialize, add/remove module, can_transfer
│   │       ├── src/states/      # AggregatorState, TokenComplianceAccount
│   │       └── src/tests/       # 16 unit tests (accounts, errors, events, pdas, transfer_checks)
│   ├── tests/                   # TypeScript integration tests
│   │   ├── solana-rwa.ts        # Entry point importing all suites
│   │   ├── token-program.ts     # Token functionality tests (819 lines)
│   │   └── security/            # Security tests (42 cases SC-001 to SC-042)
│   │       ├── solana-rwa-security.ts       # Access control, transfer, mint/burn security
│   │       ├── compliance-aggregator-security.ts # Module management security
│   │       ├── identity-registry-security.ts    # Identity registration security
│   │       └── pda-enforcement.ts             # PDA derivation enforcement
│   ├── runbooks/                # Deployment runbooks (txtx/Surfpool)
│   │   ├── deployment/main.tx           # Program deployment
│   │   ├── token-initialization/main.tx # Token state initialization
│   │   ├── compliance-initialization/main.tx # Compliance initialization
│   │   └── identity-initialization/main.tx    # Identity registry initialization
│   ├── Anchor.toml              # Anchor configuration (Program IDs, cluster)
│   ├── Cargo.toml               # Rust workspace (3 programs)
│   ├── txtx.yml                 # Surfpool manifest (runbooks, signers, variables)
│   └── idl_*.json               # Generated IDLs for each program
│
├── web/                         # Frontend Application (Next.js 14)
│   ├── src/
│   │   ├── app/                 # App Router
│   │   │   ├── layout.tsx       # Root layout with SolanaProvider + QueryClient
│   │   │   ├── page.tsx         # Home page
│   │   │   ├── deploy/page.tsx  # Token deployment page
│   │   │   └── manage/page.tsx  # Complete management dashboard
│   │   ├── components/          # React components
│   │   │   ├── WalletConnect.tsx      # Wallet selector
│   │   │   ├── NetworkStatus.tsx      # Network indicator
│   │   │   └── NotificationContainer.tsx # Notifications
│   │   ├── hooks/               # Custom hooks
│   │   │   ├── useTokenActions.ts       # Token operations (1500+ lines)
│   │   │   ├── useComplianceActions.ts  # Compliance operations
│   │   │   ├── useIdentityActions.ts    # Identity operations
│   │   │   ├── useSolanaConnection.ts   # RPC connection management
│   │   │   └── useWalletManager.ts      # Wallet management
│   │   ├── anchor/              # Anchor client
│   │   │   ├── client.ts        # Instruction builders and TX execution
│   │   │   ├── pdas.ts          # PDA derivation (balance, frozen, agent, etc.)
│   │   │   ├── solana-rwa.ts    # Serialization and builders for solana-rwa
│   │   │   ├── compliance.ts    # Builders for compliance-aggregator
│   │   │   ├── identity.ts      # Builders for identity-registry
│   │   │   └── idl/             # Embedded IDLs for typing
│   │   ├── providers/           # Context providers
│   │   │   └── SolanaProvider.tsx # Global Solana provider
│   │   ├── config/              # Configuration
│   │   │   └── solana.ts        # Network URLs and Program IDs
│   │   └── wallet/              # Wallet system
│   │       ├── WalletProvider.tsx # Wallet provider with logging
│   │       ├── types.ts         # TypeScript types for wallets
│   │       └── logger.ts        # Logger with levels and filters
│   └── package.json
│
├── docs/                        # Documentation
│   ├── ARQUITECTURA.md          # Technical architecture with UML diagrams
│   ├── DESPLIEGUE.md            # Step-by-step deployment guide
│   ├── SURFPOOL_TXTX.md         # Complete Surfpool and txtx guide (IaC)
│   └── USUARIO_GUIDE.md         # User guide for /manage interface
│
├── plans/                       # Development plans
│   ├── architecture-audit-and-optimization-plan.md
│   ├── git-commit-plan.md
│   ├── solana-integrity-verification-plan.md
│   └── test-refactoring-plan.md
│
├── README.md                    # This file
└── CONTRIBUTING.md              # Contribution guidelines
```

---

## 🏗️ Architecture

### Component Diagram

```mermaid
graph TB
    subgraph Browser["🌐 User Browser"]
        subgraph Frontend["Next.js Frontend"]
            Home["📄 Home Page"]
            Deploy["🚀 Deploy Page"]
            Manage["⚙️ Manage Page"]

            subgraph Hooks["Hooks Layer"]
                useToken["useTokenActions"]
                useCompliance["useComplianceActions"]
                useIdentity["useIdentityActions"]
                useWallet["useWalletManager"]
            end

            subgraph AnchorClient["Anchor Client"]
                PDA["PDA Derivation"]
                Builders["Instruction Builders"]
                Executor["TX Execution"]
            end
        end
    end

    subgraph Solana["⛓️ Solana Blockchain"]
        subgraph Programs["Smart Contracts (Anchor)"]
            subgraph RWA["solana-rwa"]
                RWA_Bal["Balances"]
                RWA_Supply["Supply Management"]
                RWA_Freeze["Freeze/Unfreeze"]
                RWA_Agents["Agent Management"]
            end

            subgraph Identity["identity-registry"]
                ID_Registry["KYC Registry"]
                ID_Data["Identity Data"]
                ID_Valid["Validation"]
            end

            subgraph Compliance["compliance-aggregator"]
                CO_Modules["Module Management"]
                CO_Check["can_transfer"]
                CO_Agg["Aggregation"]
            end
        end

        subgraph PDAs["PDA Accounts"]
            BalancePDA["BalanceEntry"]
            FrozenPDA["FrozenEntry"]
            AgentPDA["AgentEntry"]
            IdentityPDA["IdentityAccount"]
            CompliancePDA["TokenComplianceAccount"]
        end
    end

    Frontend -->|RPC HTTP| Solana
    Hooks --> AnchorClient
    AnchorClient -->|Instructions| Programs
    RWA --> PDAs
    Identity --> PDAs
    Compliance --> PDAs

    style Browser fill:#1a1a2e,stroke:#16213e,color:#fff
    style Frontend fill:#16213e,stroke:#0f3460,color:#fff
    style Solana fill:#0a3d62,stroke:#006266,color:#fff
    style Programs fill:#006266,stroke:#009432,color:#fff
    style RWA fill:#e23e57,stroke:#fff,color:#fff
    style Identity fill:#25c2a0,stroke:#fff,color:#fff
    style Compliance fill:#7c5cbf,stroke:#fff,color:#fff
    style PDAs fill:#f08080,stroke:#fff,color:#fff
```

### Use Case: Transfer Flow

```mermaid
sequenceDiagram
    participant User as 👤 User
    participant Wallet as 🔐 Wallet<br/>(Phantom/Solflare)
    participant Frontend as 🌐 Frontend<br/>(Next.js)
    participant Anchor as ⚓ Anchor Client
    participant RWA as 💰 solana-rwa
    participant Balance as 📊 BalanceEntry PDA
    participant Compliance as ✅ compliance-aggregator

    User->>Frontend: Enter transfer data
    Frontend->>Anchor: buildTransferInstruction(from, to, amount)
    Anchor->>Anchor: derivePDA(b"balance", token, from)
    Anchor->>Anchor: derivePDA(b"balance", token, to)

    Anchor->>Wallet: signTransaction(tx)
    Wallet-->>Anchor: Cryptographic signature

    Anchor->>RWA: transfer(from, to, amount)

    RWA->>RWA: Validate signers
    RWA->>Balance: Verify sufficient balance
    RWA->>Balance: Verify not frozen

    alt Valid transfer
        RWA->>Balance: from.balance -= amount
        RWA->>Balance: to.balance += amount
        RWA->>RWA: Emit TokensTransferredEvent
        RWA-->>Frontend: On-chain confirmation
        Frontend-->>User: ✅ Transfer successful
    else Insufficient balance
        RWA-->>Frontend: Error: InsufficientBalance
        Frontend-->>User: ❌ Insufficient balance
    else Frozen account
        RWA-->>Frontend: Error: AccountFrozen
        Frontend-->>User: ❌ Account frozen
    end
```

---

## 🚀 Quick Start

### Prerequisites

| Software | Version | Installation Command |
|----------|---------|---------------------|
| **Rust** | latest | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` |
| **Solana CLI** | v1.18+ | `sh -c "$(curl -sSfL https://release.solana.com/v1.18.18/install)"` |
| **Anchor CLI** | 0.30.x | `cargo install --git https://github.com/coral-xyz/anchor avm --locked` |
| **Node.js** | 18+ | `nvm install 18` |
| **Surfpool** | latest | For txtx runbook deployments |

### Quick Start (Recommended)

```bash
# 1. Build all programs
cd solana-rwa
cargo build --release

# 2. Deploy to localnet
anchor deploy

# 3. Run tests
yarn test

# 4. Start frontend
cd ../web
yarn dev
```

Frontend available at: http://localhost:3000

---

## 📝 Development

### Building Programs

```bash
cd solana-rwa

# Build all programs
cargo build --release

# Check code quality
cargo fmt --check
cargo clippy -- -D warnings

# Format code
cargo fmt
```

### Testing

```bash
cd solana-rwa

# Run all tests
cargo test --release
yarn test

# Run specific test suite
cargo test --release identity_registry
yarn test tests/token-program.ts
```

### Deployment

```bash
cd solana-rwa

# Deploy to localnet
anchor deploy

# Deploy to devnet
anchor deploy --provider.cluster devnet

# Deploy to mainnet-beta (requires upgrade authority)
anchor deploy --provider.cluster mainnet-beta
```

---

## 📚 Documentation

- **Architecture**: `docs/ARQUITECTURA.md`
- **Deployment Guide**: `docs/DESPLIEGUE.md`
- **Surfpool/Txtx Guide**: `docs/SURFPOOL_TXTX.md`
- **User Guide**: `docs/USUARIO_GUIDE.md`
- **Contribution Guidelines**: `CONTRIBUTING.md`

---

## 🤝 Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for contribution guidelines.

---

## 📄 License

This project is proprietary and confidential. All rights reserved.

---

**Last Updated:** 2026-12-23  
**Version:** 1.0.0  
**Status:** ✅ Operational
