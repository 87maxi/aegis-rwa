# AEGIS SOLANA Architecture

**Version:** 2.0  
**Last Updated:** 2026-12-25  
**Status:** ✅ Operational

---

## Executive Summary

AEGIS SOLANA is a comprehensive Real World Assets (RWA) tokenization platform built on the Solana blockchain. It implements regulatory compliance (KYC/AML), multi-token support, transfer restrictions, and extensible compliance modules through a modular architecture of interconnected smart contracts.

---

## System Overview

### Core Features

- **Multi-Token Support**: Manage multiple differentiated tokens from a single wallet via `token_id` identifiers
- **Regulatory Compliance**: Built-in KYC/AML verification, OFAC sanctions checking, and credential management
- **Transfer Restrictions**: Freeze/unfreeze accounts, authorized agent systems, and compliance validation
- **Token-2022 Integration**: SPL Token-2022 with transfer hooks for programmatic validation
- **Oracle Integration**: Price feeds (Pyth) and proof of reserves attestations
- **Emergency Controls**: Pause functionality for compliance violations

### Architecture Layers

```
┌─────────────────────────────────────────────────────────────────────┐
│                         USER INTERFACE                              │
│  ┌───────────────────────────────────────────────────────────────┐  │
│  │              Next.js 14 Frontend (Web Application)            │  │
│  │                                                               │  │
│  │  Pages:                                                       │  │
│  │    - / (Home/Landing)                                        │  │
│  │    - /deploy (Token Deployment)                              │  │
│  │    - /manage (Multi-Token Management Dashboard)              │  │
│  │                                                               │  │
│  │  Components:                                                  │  │
│  │    - WalletConnect (Wallet Selection)                        │  │
│  │    - NetworkStatus (Real-time Status)                        │  │
│  │    - NotificationContainer (Transaction Feedback)            │  │
│  │                                                               │  │
│  │  Hooks Layer:                                                 │  │
│  │    - useTokenActions (Token Operations)                      │  │
│  │    - useComplianceActions (Compliance Management)            │  │
│  │    - useIdentityActions (KYC Registration)                   │  │
│  │    - useSolanaConnection (RPC Management)                    │  │
│  │    - useWalletManager (Wallet Connection)                    │  │
│  └───────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
                              │
                              │ RPC HTTP/WebSocket
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                      SOLANA BLOCKCHAIN                              │
│                                                                     │
│  ┌───────────────────────────────────────────────────────────────┐  │
│  │                   Anchor Framework                            │  │
│  │                                                               │  │
│  │  ┌─────────────────────────────────────────────────────────┐  │  │
│  │  │         LAYER 1: Core Token Management                  │  │  │
│  │  │  ┌─────────────────────────────────────────────────┐    │  │  │
│  │  │  │  solana-rwa (Main Token Program)               │    │  │  │
│  │  │  │  ───────────────────────────────────────────    │    │  │  │
│  │  │  │  • Balance management (PDA-based)              │    │  │  │
│  │  │  │  • Supply control (mint/burn limits)           │    │  │  │
│  │  │  │  • Agent authorization system                  │    │  │  │
│  │  │  │  • Freeze/unfreeze functionality               │    │  │  │
│  │  │  │  • Ownership transfer                          │    │  │  │
│  │  │  └─────────────────────────────────────────────────┘    │  │  │
│  │  └─────────────────────────────────────────────────────────┘  │  │
│  │                              │                                  │  │
│  │  ┌─────────────────────────────────────────────────────────┐  │  │
│  │  │         LAYER 2: Identity & Compliance                  │  │  │
│  │  │  ┌──────────────────┐    ┌───────────────────────────┐  │  │  │
│  │  │  │ identity-registry  │    │ compliance-aggregator    │  │  │  │
│  │  │  │ ────────────────  │    │ ───────────────────────  │  │  │  │
│  │  │  │ • KYC Registration │    │ • Module Management      │  │  │  │
│  │  │  │ • Profile Storage  │    │ • can_transfer Validation│  │  │  │
│  │  │  │ • Identity Queries │    │ • Compliance Rules       │  │  │  │
│  │  │  └──────────────────┘    └───────────────────────────┘  │  │  │
│  │  └─────────────────────────────────────────────────────────┘  │  │
│  │                              │                                  │  │
│  │  ┌─────────────────────────────────────────────────────────┐  │  │
│  │  │         LAYER 3: Compliance Hooks & Oracles             │  │  │
│  │  │  ┌────────────┐ ┌──────────┐ ┌──────────────┐ ┌──────┐ │  │  │
│  │  │  │ compliance │ │pyth-mock │ │reserve-oracle│ │cred- │ │  │  │
│  │  │  │   -hook   │ │  (Price) │ │  (PoR)       │ │issuer│ │  │  │
│  │  │  │           │ │          │ │              │ │      │ │  │  │
│  │  │  │ • Transfer │ │ • Price  │ │ • Multi-sig  │ │ • KYC│ │  │  │
│  │  │  │   Validation│ │ Feeds    │ │ Attestation  │ │/AML  │ │  │  │
│  │  │  │ • Pause    │ │          │ │              │ │creds │ │  │  │
│  │  │  │   Control  │ │          │ │              │ │      │ │  │  │
│  │  │  └────────────┘ └──────────┘ └──────────────┘ └──────┘ │  │  │
│  │  └─────────────────────────────────────────────────────────┘  │  │
│  └───────────────────────────────────────────────────────────────┘  │
│                                                                     │
│  ┌───────────────────────────────────────────────────────────────┐  │
│  │                      PDA Accounts                             │  │
│  │  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────┐   │  │
│  │  │  TokenState     │  │ BalanceEntry    │  │ FrozenEntry │   │  │
│  │  │ [b"token",…]    │  │ [b"balance",…]  │  │ [b"frozen",…│   │  │
│  │  └─────────────────┘  └─────────────────┘  └─────────────┘   │  │
│  │  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────┐   │  │
│  │  │  AgentEntry     │  │ IdentityAccount │  │ Compliance  │   │  │
│  │  │ [b"agent",…]    │  │ [b"identity",…] │  │ Aggregator  │   │  │
│  │  └─────────────────┘  └─────────────────┘  └─────────────┘   │  │
│  └───────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Smart Contracts

### 1. solana-rwa (Main Token Program)

**Program ID (Localnet):** `CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp`

#### Purpose
Core tokenization program managing balances, supply control, authorized agents, freeze states, and multi-token differentiation.

#### Data Models

**TokenState** (PDA: `[b"token", owner, token_id]`)
```rust
pub struct TokenState {
    pub owner: Pubkey,              // Token owner/admin
    pub freeze_authority: Pubkey,   // Freezing authority
    pub name: String,               // Token name (max 32 chars)
    pub symbol: String,             // Token symbol (max 10 chars)
    pub decimals: u8,               // Decimal places (0-18)
    pub token_id: [u8; 16],         // Multi-token identifier
    pub total_supply: u64,          // Total minted supply
    pub max_supply: u64,            // Maximum mintable supply
    pub bump: u8,                   // PDA bump seed
}
```

**BalanceEntry** (PDA: `[b"balance", token, wallet]`)
```rust
pub struct BalanceEntry {
    pub wallet: Pubkey,    // Wallet address
    pub balance: u64,      // Token balance
    pub bump: u8,          // PDA bump seed
}
```

**FrozenEntry** (PDA: `[b"frozen", token, wallet]`)
```rust
pub struct FrozenEntry {
    pub wallet: Pubkey,    // Frozen wallet
    pub bump: u8,          // PDA bump seed
}
```

**AgentEntry** (PDA: `[b"agent", token, agent]`)
```rust
pub struct AgentEntry {
    pub agent: Pubkey,       // Agent address
    pub token: Pubkey,       // Associated token
    pub bump: u8,            // PDA bump seed
}
```

#### Instructions

| Instruction | Permissions | Description |
|-------------|-------------|-------------|
| `initialize(name, symbol, decimals, token_id)` | Owner (payer) | Create TokenState PDA with metadata |
| `mint(to, amount)` | Authorized Agent | Mint tokens up to MAX_SUPPLY limit |
| `burn(from, amount)` | Authorized Agent | Destroy tokens, reduce total_supply |
| `transfer(from, to, amount)` | Sender (signer) | Transfer between balance PDAs |
| `freeze_account(account)` | Freeze Authority | Create frozen entry, block transfers |
| `unfreeze_account(account)` | Freeze Authority | Remove frozen entry |
| `add_agent(agent)` | Owner | Add authorized agent |
| `remove_agent()` | Agent (self) | Agent resigns |
| `transfer_owner(new_owner)` | Owner | Transfer all admin permissions |
| `transfer_freeze_authority(new_auth)` | Freeze Authority | Transfer freeze control |

#### Events

```rust
TokensMintedEvent {
    token: Pubkey,
    to: Pubkey,
    amount: u64
}

TokensBurnedEvent {
    token: Pubkey,
    from: Pubkey,
    amount: u64
}

TokensTransferredEvent {
    token: Pubkey,
    from: Pubkey,
    to: Pubkey,
    amount: u64
}
```

---

### 2. identity-registry (KYC Registry)

**Program ID (Localnet):** `2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu`

#### Purpose
On-chain identity registry storing KYC credentials with profile metadata.

#### Data Models

**IdentityRegistryState** (PDA: `[b"registry"]`)
```rust
pub struct IdentityRegistryState {
    pub owner: Pubkey,        // Registry administrator
    pub registry_bump: u8,    // PDA bump seed
}
```

**IdentityAccount** (PDA: `[b"identity", registry, owner]`)
```rust
pub struct IdentityAccount {
    pub wallet: Pubkey,                       // Wallet address
    pub identity: Pubkey,                     // DID/Identity Pubkey
    pub name: String,                         // Full name (max 32)
    pub symbol: String,                       // Symbol (max 10)
    pub identity_data: String,                // Additional data (max 64)
    pub metadata_uri: String,                 // Metadata URI (max 128)
    pub registry_bump: u8,                    // PDA bump
    pub owner_bump: u8,                       // Owner PDA bump
}
```

#### Instructions

| Instruction | Permissions | Description |
|-------------|-------------|-------------|
| `initialize()` | Payer | Create IdentityRegistryState |
| `register_identity(wallet, identity)` | Wallet owner | Register identity link |
| `register_identity_with_data(wallet, name, symbol, identity_data, metadata_uri)` | Wallet owner | Register with profile |
| `update_identity(name, symbol, identity_data, metadata_uri)` | Owner/Admin | Update profile |
| `remove_identity()` | Identity owner | Remove registration |

#### Security Validations

- **WalletMismatch**: Registered wallet must match signer
- **StringTooLong**: Name (32), Symbol (10), Identity Data (64), Metadata URI (128)
- **AlreadyRegistered / NotRegistered**: Duplicate/existence checks

---

### 3. compliance-aggregator (Compliance Engine)

**Program ID (Localnet):** `FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD`

#### Purpose
Modular rules engine for validating transfers against multiple compliance modules.

#### Data Models

**AggregatorState** (PDA: `[b"aggregator"]`)
```rust
pub struct AggregatorState {
    pub owner: Pubkey,            // Admin owner
    pub aggregator_bump: u8,      // PDA bump
}
```

**TokenComplianceAccount** (PDA: `[b"compliance", aggregator, token]`)
```rust
pub struct TokenComplianceAccount {
    pub token: Pubkey,            // Associated token
    pub modules: [Pubkey; 10],    // Module addresses (max 10)
    pub module_count: u16,        // Active module count
    pub bump: u8,                 // PDA bump
}
```

#### Instructions

| Instruction | Permissions | Description |
|-------------|-------------|-------------|
| `initialize()` | Payer | Create AggregatorState |
| `add_module(token, module)` | Owner | Add module to token |
| `add_module_to_existing(module)` | Owner | Add to existing TokenComplianceAccount |
| `remove_module(module)` | Owner | Remove module (swap-and-pop) |
| `can_transfer(token, sender, recipient, amount)` | Public | Validate transfer compliance |

---

### 4. compliance-hook (TransferHook)

**Program ID (Localnet):** `6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS`

#### Purpose
Token-2022 transfer hook validating all transfers against compliance rules.

#### Config Account (PDA: `[b"config"]`)
```rust
pub struct ConfigAccount {
    kyc_required: bool,               // KYC requirement flag
    ofac_check: bool,                 // Sanctions check flag
    max_transfer_amount: Option<u64>, // Optional transfer limit
}
```

#### Instructions

| Instruction | Permissions | Description |
|-------------|-------------|-------------|
| `initialize()` | Payer/Authority | Create config account |
| `update_config(kyc_required, ofac_check, max_transfer_amount)` | Authority | Update compliance rules |
| `emergency_pause(reason)` | Authority | Halt all transfers |
| `emergency_unpause()` | Authority | Resume transfers |
| `transfer_hook(source, amount, account_data)` | System | Automatic transfer validation |

#### Transfer Hook Validation Flow

1. Check emergency pause status
2. Validate KYC credential if required
3. Check OFAC/sanctions list if enabled
4. Validate price feed if configured
5. Verify proof of reserves attestation if enabled

---

### 5. credential-issuer (KYC/AML Credentials)

**Program ID (Localnet):** `51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw`

#### Purpose
Issue and manage KYC/AML credentials with hash-based PDA derivation.

#### Credential Types
- `KYC_BYTES` - KYC credential (1 year expiry)
- `AML_BYTES` - AML credential (2 year expiry)
- `BOTH_BYTES` - Combined credentials

#### Instructions

| Instruction | Permissions | Description |
|-------------|-------------|-------------|
| `initialize()` | Payer/Authority | Create issuer state |
| `issue_credential(user_did, cred_type, algorithm_version, metadata, expiry)` | Authority | Issue new credential |
| `verify_credential(credential)` | Public | Verify credential validity |
| `revoke_credential(credential)` | Authority | Revoke credential |

---

### 6. compliance-oracle (OFAC/Sanctions)

**Program ID (Localnet):** `2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa`

#### Purpose
Sanctions list validation for OFAC compliance.

#### Instructions
- `check_ofac(address)` - Verify address not on sanctions list
- `update_sanctions_list(sanctioned_addresses)` - Update blacklisted addresses

---

### 7. pyth-mock (Price Feed)

**Program ID (Localnet):** `5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU`

#### Purpose
Mock price feed for price validation during development/testing.

---

### 8. reserve-oracle (Proof of Reserves)

**Program ID (Localnet):** `66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc`

#### Purpose
Multi-signature attestation validation for proof of reserves.

#### Instructions
- `validate_attestation(token, signature_set)` - Verify reserve attestation

---

## Frontend Architecture

### Component Structure

```
web/src/
├── app/
│   ├── layout.tsx           # Root layout (SolanaProvider, QueryClient)
│   ├── page.tsx             # Home/Landing page
│   ├── deploy/
│   │   └── page.tsx         # Token deployment form
│   └── manage/
│       └── page.tsx         # Multi-token management dashboard
│
├── components/
│   ├── WalletConnect.tsx    # Wallet selector (Phantom, Solflare, etc.)
│   ├── NetworkStatus.tsx    # Network connection indicator
│   └── NotificationContainer.tsx # Transaction feedback
│
├── hooks/
│   ├── useTokenActions.ts           # Token program operations
│   ├── useComplianceActions.ts      # Compliance management
│   ├── useIdentityActions.ts        # Identity registry ops
│   ├── useSolanaConnection.ts       # RPC connection
│   └── useWalletManager.ts          # Wallet management
│
├── anchor/
│   ├── client.ts                # TX execution
│   ├── pdas.ts                  # PDA derivation helpers
│   ├── solana-rwa.ts            # Token program builders
│   ├── compliance.ts            # Compliance aggregator
│   ├── identity.ts              # Identity registry
│   └── idl/                     # Embedded IDLs
│
├── providers/
│   └── SolanaProvider.tsx       # Global Solana context
│
└── wallet/
    ├── WalletProvider.tsx       # Wallet context provider
    ├── types.ts                 # TypeScript types
    └── logger.ts                # Transaction logger
```

### Custom Hooks

**useTokenActions** - Token Operations
```typescript
{
  initialize(name, symbol, decimals, token_id): Promise<void>
  mint(to, amount): Promise<void>
  burn(from, amount): Promise<void>
  transfer(from, to, amount): Promise<void>
  freezeAccount(account): Promise<void>
  unfreezeAccount(account): Promise<void>
  addAgent(agent): Promise<void>
  removeAgent(): Promise<void>
  transferOwner(newOwner): Promise<void>
  transferFreezeAuthority(newAuth): Promise<void>
}
```

**useComplianceActions** - Compliance Management
```typescript
{
  initialize(): Promise<void>
  addModule(token, module): Promise<void>
  removeModule(module): Promise<void>
  canTransfer(token, sender, recipient, amount): Promise<ComplianceCheck>
}
```

**useIdentityActions** - Identity Operations
```typescript
{
  initialize(): Promise<void>
  registerIdentity(wallet, name, symbol, identity_data, metadata_uri): Promise<void>
  updateIdentity(name, symbol, identity_data, metadata_uri): Promise<void>
  removeIdentity(): Promise<void>
}
```

---

## Security Architecture

### PDA Derivation Security

All program-derived addresses use cryptographic seeds:

```rust
// TokenState
let (token_pda, bump) = Pubkey::find_program_address(
    &[b"token", owner.as_ref(), token_id],
    program_id,
);

// BalanceEntry
let (balance_pda, bump) = Pubkey::find_program_address(
    &[b"balance", token.as_ref(), wallet.as_ref()],
    program_id,
);

// FrozenEntry
let (frozen_pda, bump) = Pubkey::find_program_address(
    &[b"frozen", token.as_ref(), wallet.as_ref()],
    program_id,
);

// AgentEntry
let (agent_pda, bump) = Pubkey::find_program_address(
    &[b"agent", token.as_ref(), agent.as_ref()],
    program_id,
);
```

### Access Control Matrix

| Resource | Owner | Agent | Freezer | Public |
|----------|-------|-------|---------|--------|
| TokenState | ✅ Full | ❌ | ❌ | ✅ Read |
| Mint | ❌ | ✅ | ❌ | ❌ |
| Burn | ❌ | ✅ | ❌ | ❌ |
| Transfer | ❌ | ❌ | ❌ | ✅ (signer) |
| Freeze Account | ❌ | ❌ | ✅ | ❌ |
| Add Agent | ✅ | ❌ | ❌ | ❌ |
| Remove Agent | ✅ | ✅ (self) | ❌ | ❌ |

### Multi-Token Isolation

Each `token_id` creates isolated:
- TokenState PDA
- Balance entries per wallet
- Frozen accounts per wallet
- Agent list
- Compliance modules

```rust
// Unique per token_id
[ b"token", owner, token_id ] → TokenState
[ b"balance", token, wallet ] → BalanceEntry
[ b"frozen", token, wallet ] → FrozenEntry
```

---

## Error Handling

### Core Error Codes

| Error | Code | Description |
|-------|------|-------------|
| Unauthorized | 500 | Invalid signer/authority |
| InsufficientBalance | 501 | Insufficient token balance |
| AccountFrozen | 502 | Target account is frozen |
| InvalidAmount | 503 | Zero or invalid amount |
| MaxSupplyExceeded | 504 | Mint would exceed MAX_SUPPLY |
| DuplicateAgent | 505 | Agent already registered |
| ModuleNotFound | 506 | Compliance module not found |
| ComplianceViolation | 507 | Transfer blocked by compliance |
| EmergencyPaused | 508 | Transfers halted |
| InvalidCredential | 509 | KYC/AML credential invalid |

---

## Development Workflow

### Build Commands

```bash
# Build all programs
cd solana-rwa
cargo build --release

# Check code quality
cargo fmt --check
cargo clippy -- -D warnings

# Format code
cargo fmt

# Run tests
cargo test --release
```

### Test Commands

```bash
# Anchor tests
anchor test

# TypeScript integration tests
yarn test

# Run specific test suite
cargo test --release solana_rwa
```

### Deployment Commands

```bash
# Deploy to localnet
anchor deploy

# Deploy to devnet
anchor deploy --provider.cluster devnet

# Deploy with Surfpool/txtx
txtx run deployment --environment localnet
```

---

## File Organization

```
kyc_aml_solana/
├── solana-rwa/
│   ├── programs/
│   │   ├── solana-rwa/          # Main token program
│   │   │   ├── src/
│   │   │   │   ├── lib.rs       # Instructions, programs
│   │   │   │   ├── states/      # Account definitions
│   │   │   │   ├── pdas/        # PDA derivations
│   │   │   │   ├── errors/      # ErrorCode enum
│   │   │   │   ├── events/      # Event definitions
│   │   │   │   └── tests/       # Unit tests
│   │   │   └── Cargo.toml
│   │   ├── identity-registry/   # KYC registry
│   │   ├── compliance-aggregator/ # Compliance engine
│   │   └── compliance-hook/     # Transfer hook
│   ├── tests/                   # Integration tests
│   │   ├── token-program.ts
│   │   └── security/            # Security tests
│   ├── runbooks/                # txtx deployment scripts
│   ├── Anchor.toml
│   ├── Cargo.toml
│   └── txtx.yml
│
├── web/
│   ├── src/
│   │   ├── app/                 # Next.js pages
│   │   ├── components/          # React components
│   │   ├── hooks/               # Custom hooks
│   │   ├── anchor/              # Anchor client
│   │   ├── providers/           # Context providers
│   │   └── wallet/              # Wallet system
│   └── package.json
│
├── docs/                        # Consolidated documentation
│   ├── architecture/
│   ├── deployment/
│   ├── api/
│   ├── development/
│   ├── security/
│   ├── audits/
│   └── reference/
│
└── README.md                    # Project overview
```

---

## Version History

| Version | Date | Changes |
|---------|------|---------|
| 2.0 | 2026-12-25 | Multi-token support, 8 integrated programs |
| 1.0 | 2024-12-24 | Initial 3-program architecture |

---

**For deployment guides, API documentation, and audit reports, see the respective sections in `/docs/`.**
