# AEGIS SOLANA

Real World Assets (RWA) Tokenization Platform with Regulatory Compliance on Solana

AEGIS SOLANA is a comprehensive blockchain platform for tokenizing real-world assets with built-in KYC/AML compliance, transfer restrictions, and multi-token management. Built with Anchor Framework (Rust) smart contracts and Next.js frontend.

## Overview

### Key Features

- **Multi-Token Support**: Manage multiple differentiated tokens from a single wallet via unique `token_id` identifiers
- **Regulatory Compliance**: Built-in KYC/AML verification, OFAC sanctions checking, and Proof of Reserves
- **Transfer Restrictions**: Freeze/unfreeze accounts, authorized agent system, and configurable transfer limits
- **Token-2022 Integration**: SPL Token-2022 with programmatic transfer hooks for automatic compliance validation
- **Oracle Integration**: Price feeds (Pyth) and proof of reserves attestations
- **Emergency Controls**: Pause functionality for compliance violations

### Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     USER INTERFACE                              │
│  Next.js 14 Frontend:                                          │
│  - /deploy: Token deployment                                   │
│  - /manage: Multi-token management                             │
│  - Wallet connection (Phantom, Solflare, Ledger)               │
└─────────────────────────────────────────────────────────────────┘
                            │
                            │ RPC HTTP/WebSocket
                            ▼
┌─────────────────────────────────────────────────────────────────┐
│                    SOLANA BLOCKCHAIN                            │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │ Layer 1: Core Token Management                           │  │
│  │  • solana-rwa: Token states, balances, agents            │  │
│  └──────────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │ Layer 2: Identity & Compliance                           │  │
│  │  • identity-registry: KYC identity registry              │  │
│  │  • compliance-aggregator: Modular rules engine           │  │
│  └──────────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │ Layer 3: Hooks & Oracles                                 │  │
│  │  • compliance-hook: Transfer hook                        │  │
│  │  • credential-issuer: KYC/AML credentials                │  │
│  │  • compliance-oracle: OFAC/sanctions                     │  │
│  │  • pyth-mock: Price feeds                                │  │
│  │  • reserve-oracle: Proof of reserves                     │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

## Programs

| Program | Purpose |
|---------|---------|
| `solana-rwa` | Core tokenization (balances, supply, freeze, agents) |
| `identity-registry` | KYC identity registry with profile data |
| `compliance-aggregator` | Modular compliance rules engine |
| `compliance-hook` | Token-2022 transfer hook |
| `credential-issuer` | KYC/AML credential management |
| `compliance-oracle` | OFAC/sanctions validation |
| `pyth-mock` | Mock price feed for testing |
| `reserve-oracle` | Proof of reserves attestation |

## Quick Start

### Prerequisites

```bash
# Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/v1.18.18/install)"

# Anchor CLI
cargo install --git https://github.com/coral-xyz/anchor avm --locked
avm install 0.30.1
avm use 0.30.1

# Node.js 18+
nvm install 18
```

### Build & Deploy

```bash
cd solana-rwa

# Build all programs
cargo build --release

# Start local validator
solana-test-validator --reset

# Deploy programs
anchor deploy

# Start frontend
cd ../web
npm install
npm run dev
```

Access the application at **http://localhost:3000**

## Documentation

Full documentation is available in the `/docs` directory:

| Document | Description |
|----------|-------------|
| [Architecture](docs/architecture/ARCHITECTURE.md) | Complete system architecture |
| [Deployment](docs/deployment/DEPLOYMENT.md) | Deployment guide (localnet, production) |
| [API Reference](docs/api/API_DOCS.md) | All program instructions |
| [Development](docs/development/DEVELOPMENT.md) | Development workflow |
| [Security](docs/security/SECURITY.md) | Security architecture |
| [Program IDs](docs/reference/PROGRAM_IDS.md) | Program ID reference |
| [ADRs](docs/architecture/) | Architecture Decision Records |

## Structure

```
aegis-rwa/
├── solana-rwa/            # Smart Contracts (Anchor)
│   ├── programs/          # 8 Anchor programs
│   ├── tests/             # Integration tests
│   ├── runbooks/          # txtx deployment scripts
│   ├── Anchor.toml
│   └── Cargo.toml
├── web/                   # Frontend (Next.js 14)
│   ├── src/
│   │   ├── app/          # App Router pages
│   │   ├── components/   # React components
│   │   ├── hooks/        # Custom hooks
│   │   └── anchor/       # Anchor client
│   └── package.json
├── docs/                  # Documentation
│   ├── architecture/
│   ├── deployment/
│   ├── api/
│   ├── development/
│   ├── security/
│   ├── audits/
│   └── reference/
└── README.md
```

## Testing

```bash
# Rust unit tests
cargo test --release

# TypeScript integration tests
cd solana-rwa
yarn test

# All tests passing: 82+ Rust tests, 100+ TypeScript tests
```

## Security

- **PDA Derivation**: All accounts use cryptographic PDA derivation
- **Access Control**: Role-based permissions (Owner, Agent, Freeze Authority)
- **Compliance Validation**: KYC, OFAC, price feeds, and reserves checks
- **Emergency Pause**: Immediate transfer halt capability
- **Audit Status**: ✅ Security audit completed

## License

Proprietary and confidential. All rights reserved.

---

**Version:** 2.0.0  |  **Status:** ✅ Production Ready  |  **Last Updated:** 2026-12-25
