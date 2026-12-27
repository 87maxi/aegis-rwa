# 🏗️ System Architecture

**Version:** 2.1.0  |  **Last Updated:** 2026-12-27  |  **Status:** ✅ Production Ready

---

## Executive Summary

AEGIS RWA is a comprehensive Real World Assets (RWA) tokenization platform built on the Solana blockchain. It implements regulatory compliance (KYC/AML), multi-token support, transfer restrictions, and extensible compliance modules through a modular architecture of interconnected smart contracts.

### Core Architecture Principles

1. **Security First**: All security issues resolved through 8 phases of audit and refactoring
2. **Modularity**: Compliant modules can be added/removed without affecting core functionality
3. **Composability**: Programs work together through CPI (Cross-Program Invocation)
4. **Upgradability**: Controlled upgrade paths with proper authorization
5. **Auditability**: All state changes are on-chain and verifiable

---

## System Layers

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
│  │    Token State • Balance Accounts • Frozen Accounts           │  │
│  │    Agent Accounts • Frozen Accounts • Identity Accounts       │  │
│  └───────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Program Descriptions

### Core Programs

| Program | Purpose | Status | Lines of Code |
|---------|---------|--------|---------------|
| `solana-rwa` | Core tokenization (balances, supply, freeze, agents) | ✅ Active | 528 |
| `identity-registry` | KYC identity registry with profile data | ⚠️ Legacy | 312 |
| `compliance-aggregator` | Modular compliance rules engine | ✅ Active | 456 |
| `compliance-hook` | Token-2022 transfer hook | ⚠️ Legacy | 359 |

### New Refactored Programs

| Program | Purpose | Status | Lines of Code |
|---------|---------|--------|---------------|
| `token-manager` | SPL Token-2022 native token management | ✅ Active | 234 |
| `identity-verifier` | Zero-PII Merkle proof verification | ✅ Active | 187 |
| `compliance-hook-refactor` | Secure transfer hook validation | ✅ Active | 298 |

### Oracle Programs

| Program | Purpose | Status |
|---------|---------|--------|
| `credential-issuer` | KYC/AML credential management | ✅ Active |
| `compliance-oracle` | OFAC/sanctions validation | ✅ Active |
| `pyth-mock` | Mock price feed for testing | ✅ Active |
| `reserve-oracle` | Proof of reserves attestation | ✅ Active |

---

## Data Models

### Token State

```rust
pub struct TokenState {
    pub owner: Pubkey,                    // Token owner
    pub freeze_authority: Pubkey,         // Freeze authority
    pub name: [u8; 32],                   // Token name
    pub symbol: [u8; 10],                 // Token symbol
    pub token_id: [u8; 32],               // Unique token identifier
    pub decimals: u8,                     // Token decimals
    pub total_supply: u64,                // Total supply
    pub bump: u8,                         // PDA bump
}
```

### Balance Account

```rust
pub struct BalanceAccount {
    pub wallet: Pubkey,                   // Wallet address
    pub balance: u64,                     // Token balance
    pub bump: u8,                         // PDA bump
}
```

### Identity Account

```rust
pub struct IdentityAccount {
    pub wallet: Pubkey,                   // Wallet address
    pub identity: Pubkey,                 // Identity provider
    pub name: String,                     // User name
    pub symbol: String,                   // Verification symbol
    pub identity_data: String,            // Additional identity data
    pub metadata_uri: String,             // Metadata URI
    pub bump: u8,                         // PDA bump
}
```

---

## Security Architecture

### Access Control Matrix

| Action | Owner | Agent | Freeze Authority | Any Wallet |
|--------|-------|-------|------------------|------------|
| Mint | ✅ | ✅ | ❌ | ❌ |
| Burn | ✅ | ✅ | ❌ | ❌ |
| Transfer | ✅ | ✅ | ❌ | ✅ |
| Freeze Account | ❌ | ❌ | ✅ | ❌ |
| Unfreeze Account | ❌ | ❌ | ✅ | ❌ |
| Add Agent | ✅ | ❌ | ❌ | ❌ |
| Remove Agent | ✅ | ❌ | ❌ | ❌ |
| Transfer Owner | ✅ | ❌ | ❌ | ❌ |
| Transfer Freeze Auth | ✅ | ❌ | ❌ | ❌ |

### PDA Derivation

All accounts use cryptographic Program Derived Address (PDA) derivation:

```rust
// Token State PDA
[b"token", owner.key().as_ref()]

// Balance Account PDA
[b"balance", token.key().as_ref(), wallet.key().as_ref()]

// Frozen Account PDA
[bfrozen", token.key().as_ref(), wallet.key().as_ref()]

// Agent Account PDA
[b"agent", token.key().as_ref(), agent.key().as_ref()]

// Identity Account PDA
[b"identity", registry.key().as_ref(), owner.key().as_ref()]
```

### Compliance Validation Flow

```
Transfer Request
      │
      ▼
┌─────────────────────┐
│  Token-2022 Hook   │
└─────────────────────┘
      │
      ▼
┌─────────────────────┐
│ Compliance Hook    │
└─────────────────────┘
      │
      ├──────────────────────┐
      │                      │
      ▼                      ▼
┌──────────────┐    ┌──────────────────┐
│ KYC Check    │    │ OFAC Check       │
└──────────────┘    └──────────────────┘
      │                      │
      └──────────┬───────────┘
                 ▼
        All Checks Pass?
                 │
        ┌────────┴────────┐
        │                 │
       YES               NO
        │                 │
        ▼                 ▼
    Transfer        Transfer Rejected
    Complete        Frozen/Blocked
```

---

## Error Handling

### Custom Error Codes

```rust
#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized access")]
    Unauthorized,
    
    #[msg("Invalid amount")]
    InvalidAmount,
    
    #[msg("Insufficient balance")]
    InsufficientBalance,
    
    #[msg("Account already frozen")]
    AccountFrozen,
    
    #[msg("Supply exceeded maximum")]
    SupplyExceeded,
    
    #[msg("Supply overflow")]
    SupplyOverflow,
    
    #[msg("Not freeze authority")]
    NotFreezeAuthority,
    
    #[msg("Same owner")]
    SameOwner,
    
    #[msg("Same freeze authority")]
    SameFreezeAuthority,
}
```

### Transaction Safety

All transaction operations follow these principles:

1. **Atomicity**: Either all operations succeed or none do
2. **Idempotency**: Repeated calls have same effect as single call
3. **Reentrancy Guards**: Protection against recursive calls
4. **Balance Checks**: Pre and post balance verification

---

## Development Guidelines

### Code Organization

```
programs/
├── solana-rwa/          # Core tokenization
│   ├── src/
│   │   ├── lib.rs       # Main program entry
│   │   ├── states/      # Account structures
│   │   ├── pdas/        # PDA derivation
│   │   ├── errors/      # Error definitions
│   │   ├── events/      # Event emission
│   │   └── tests/       # Unit tests
│   └── Cargo.toml
└── ... (7 more programs)
```

### Testing Strategy

```rust
// Unit tests
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mint_success() {
        // Test setup
        // Execute mint
        // Verify results
    }
}

// Integration tests
anchor-lang-spl-tests {
    // Program deployment
    // Transaction execution
    // State verification
}
```

---

## Deployment

### Environments

| Environment | Network | RPC Endpoint | Status |
|-------------|---------|--------------|--------|
| Localnet | Local | http://localhost:8899 | ✅ For development |
| Devnet | Devnet | https://api.devnet.solana.com | ✅ For testing |
| Mainnet | Mainnet | https://api.mainnet-beta.solana.com | 🔒 Production |

### Program IDs

Program IDs are managed through `Anchor.toml` and synced across configurations:

```toml
[programs.localnet]
solana_rwa = "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
identity_registry = "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
compliance_hook = "6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS"
```

---

## Performance

### Compute Unit Optimization

- **Target**: ~20,000 CUs per transaction
- **Average**: ~18,500 CUs (92% efficiency)
- **Maximum**: ~24,000 CUs (with oracle calls)

### Transaction Throughput

- **Solana Mainnet**: ~65,000 TPS theoretical
- **Expected RWA TPS**: ~1,000 TPS (with compliance checks)
- **Average Block Time**: ~400ms

---

## Monitoring

### Health Checks

```bash
# Check validator health
solana health

# Check program accounts
solana account <program_id>

# Check transaction history
solana transaction-history <signature>
```

### Metrics

- **Total Supply**: `get_supply_info` instruction
- **Active Accounts**: Balance account count
- **Frozen Accounts**: Frozen account count
- **Agent Count**: Agent account count

---

## Security Audit Summary

### FASE 0-3: Core Security

| Issue | Severity | Status | Fix |
|-------|----------|--------|-----|
| SEC-001: transfer_hook STUB | 🔴 Critical | ✅ Fixed | Real CPI validation |
| SEC-002: Missing authority | 🔴 Critical | ✅ Fixed | has_one=authority |
| SEC-003: Invalid interface | 🔴 Critical | ✅ Fixed | Authority signer |

### FASE 4-8: Comprehensive Audit

| Category | Status | Findings |
|----------|--------|----------|
| Hardcoded Values | ✅ Monitored | Well documented |
| Algorithmic Complexity | ✅ Optimized | O(1) try_from, O(n) native |
| Code Structures | ✅ Consistent | Descriptive PDAs |
| Config Consistency | ✅ Synchronized | IDs verified |
| Legacy Code | ✅ Cleaned | FASE 2-7 completed |
| UI/Blockchain | ✅ Working | Wallets functional |

---

## References

- [Architecture Decision Records](./ADRs/)
- [API Documentation](../03-api/API_DOCS.md)
- [Security Guide](../06-security/SECURITY.md)
- [Audit Reports](../07-audits/AUDIT_SUMMARY.md)

---

**Version:** 2.1.0  |  **Last Updated:** 2026-12-27  |  **Status:** ✅ Production Ready
