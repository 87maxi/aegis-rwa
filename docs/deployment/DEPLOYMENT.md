# Deployment Guide - AEGIS SOLANA

**Version:** 2.0  
**Last Updated:** 2026-12-25  
**Environment:** Surfpool Localnet  
**Status:** ✅ Operational

---

## Table of Contents

1. [Overview](#1-overview)
2. [Prerequisites](#2-prerequisites)
3. [Program IDs](#3-program-ids)
4. [Local Deployment](#4-local-deployment)
5. [Surfpool/txtx Deployment](#5-surfpooltxtx-deployment)
6. [Post-Deployment](#6-post-deployment)
7. [Verification](#7-verification)
8. [Troubleshooting](#8-troubleshooting)

---

## 1. Overview

This guide provides complete deployment instructions for the AEGIS SOLANA platform using two methods:

1. **Anchor Deployment**: Traditional Anchor CLI-based deployment
2. **Surfpool/txtx**: Infrastructure-as-Code (IaC) deployment using runbooks

### Deployment Components

| Component | Description | Method |
|-----------|-------------|--------|
| **Smart Contracts** | 8 Anchor programs | Anchor CLI or txtx |
| **Initial State** | Program state initialization | txtx runbooks |
| **Frontend** | Next.js application | npm build |

---

## 2. Prerequisites

### System Requirements

| Software | Version | Installation |
|----------|---------|--------------|
| **Rust** | 1.70+ | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` |
| **Solana CLI** | 1.18+ | `sh -c "$(curl -sSfL https://release.solana.com/v1.18.18/install)"` |
| **Anchor CLI** | 0.30.1 | `cargo install --git https://github.com/coral-xyz/anchor avm --locked && avm install 0.30.1 && avm use 0.30.1` |
| **Node.js** | 18+ | `nvm install 18` |
| **Surfpool** | 0.4+ | Install via NPM or binary |
| **txtx** | Latest | `npm install -g @txtx/cli` |

### Verification Commands

```bash
# Verify Rust
rustc --version
cargo --version

# Verify Solana
solana --version

# Verify Anchor
avm --version
anchor --version

# Verify Node
node --version
npm --version
```

### Wallet Setup

```bash
# Create deployment wallet
solana-keygen new -o ~/.config/solana/id.json --no-bip39-passphrase

# Verify wallet exists
cat ~/.config/solana/id.json

# Configure Solana CLI
solana config set --keypair ~/.config/solana/id.json
```

---

## 3. Program IDs

### Deployed Program IDs (Localnet)

| Program | Program ID | Status |
|---------|------------|--------|
| **compliance_aggregator** | `FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD` | ✅ Deployed |
| **compliance_hook** | `6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS` | ✅ Deployed |
| **compliance_oracle** | `2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa` | ✅ Deployed |
| **credential_issuer** | `51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw` | ✅ Deployed |
| **identity_registry** | `2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu` | ✅ Deployed |
| **pyth_mock** | `5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU` | ✅ Deployed |
| **reserve_oracle** | `66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc` | ✅ Deployed |
| **solana_rwa** | `CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp` | ✅ Deployed |

### Program Consistency Check

All program IDs must match across:

```
┌─────────────────────────────────────────────────────────────────┐
│                    PROGRAM ID CONSISTENCY CHECK                 │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  1. declare_id!("...")          →  src/lib.rs                  │
│         ↓ MUST MATCH ↓                                          │
│  2. [programs.localnet]         →  Anchor.toml                 │
│         ↓ MUST MATCH ↓                                          │
│  3. environments.localnet       →  txtx.yml                    │
│         ↓ MUST MATCH ↓                                          │
│  4. Deployed program            →  Solana blockchain           │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## 4. Local Deployment (Anchor CLI)

### Step 1: Environment Preparation

```bash
cd solana-rwa

# Initialize git submodules (if applicable)
git submodule init
git submodule update

# Synchronize keys
anchor keys sync

# Verify compilation
cargo build --release
```

### Step 2: Start Local Validator

```bash
# Terminal 1: Start test validator
solana-test-validator --reset

# Optional: Configure faucet airdrops
solana config set --url http://localhost:8899

# Verify validator is running
solana ping --url http://localhost:8899
```

### Step 3: Deploy Programs

```bash
# Terminal 2: Deploy to localnet
cd solana-rwa
anchor deploy

# Verify deployment
solana program show CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp
```

### Step 4: Build Frontend

```bash
cd ../web

# Install dependencies
npm install

# Create environment file
cp .env.local.example .env.local

# Start development server
npm run dev
```

Frontend available at: **http://localhost:3000**

---

## 5. Surfpool/txtx Deployment

### Overview

Surfpool/txtx provides Infrastructure-as-Code (IaC) deployment using declarative runbooks.

### Architecture

```mermaid
graph TD
    A[Developer CLI] -->|txtx run| B[txtx Engine]
    B -->|Read config| C[txtx.yml]
    B -->|Read steps| D[runbooks/*.tx]
    B -->|Sign with| E[Signers (keys/*.json)]
    B -->|Execute RPC| F[Validator]
    F -->|Persist state| G[.surfpool/state/]
    F -->|Visualize| H[Dashboard :18488]
```

### Step 1: Start Surfpool

```bash
# Start Surfpool with airdrop
surfpool start --airdrop 100000000000

# Or use txtx manifest
surfpool start \
  --manifest-file-path ./txtx.yml \
  --airdrop 100000000000 \
  --no-tui
```

### Step 2: Verify Wallet Balance

```bash
solana balance -u http://127.0.0.1:8899
# Expected: 100.00000000 SOL
```

### Step 3: Execute Deployment Runbook

```bash
# Deploy all programs via txtx
txtx run deployment \
  --environment localnet \
  --manifest-file-path ./txtx.yml \
  --airdrop 100000000000 \
  --no-tui
```

**Expected Output:**
```
INFO Program Created - Program FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD has been deployed
INFO Program Created - Program 2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu has been deployed
INFO Program Created - Program CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp has been deployed
```

### Step 4: Execute Initialization Runbooks

The deployment runbook automatically initializes:
1. Compliance Aggregator
2. Identity Registry  
3. Token State

**Manual execution (if needed):**

```bash
# Initialize compliance aggregator
txtx run compliance-initialization --env localnet

# Initialize identity registry
txtx run identity-initialization --env localnet

# Initialize token (requires both above)
txtx run token-initialization --env localnet
```

---

## 6. txtx Runbook Structure

### txtx.yml Configuration

```yaml
name: solana-rwa
id: solana-rwa

runbooks:
  - name: deployment
    description: "Deploy all programs"
    location: ./runbooks/deployment
  - name: compliance-initialization
    description: "Initialize compliance aggregator"
    location: ./runbooks/compliance-initialization
  - name: identity-initialization
    description: "Initialize identity registry"
    location: ./runbooks/identity-initialization
  - name: token-initialization
    description: "Initialize token state"
    location: ./runbooks/token-initialization

environments:
  localnet:
    network_id: localnet
    rpc_api_url: http://127.0.0.1:8899
    payer_keypair_json: ~/.config/solana/id.json
    authority_keypair_json: ~/.config/solana/id.json

    # Program IDs - must match deployed programs
    solana_rwa_program_id: "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
    identity_registry_program_id: "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
    compliance_aggregator_program_id: "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
    
    # Token configuration
    token_name: "RWA Token"
    token_symbol: "RWA"
    token_decimals: 9
```

### Runbook (.tx) Anatomy

A runbook file has 5 sections:

```txtx
# Section 1: Addon - SVM Configuration
addon "svm" {
    rpc_api_url = input.rpc_api_url
    network_id = input.network_id
}

# Section 2: Signers - Transaction Signers
signer "payer" "svm::secret_key" {
    description = "Pays fees"
    keypair_json = input.payer_keypair_json
}

signer "authority" "svm::secret_key" {
    description = "Authority for operations"
    keypair_json = input.authority_keypair_json
}

# Section 3: Variables - Local Variables
variable "program_id" {
    value = input.solana_rwa_program_id
}

variable "program" {
    value = svm::get_program_from_anchor_project("solana_rwa")
}

# Section 4: Actions - Transactions to Execute
action "initialize_token" "svm::process_instructions" {
    description = "Initialize token state"
    signers = [signer.payer]

    instruction {
        program_id = variable.program_id
        program_idl = variable.program.idl
        instruction_name = "initialize"
        instruction_args = [variable.token_name, variable.token_symbol, variable.token_decimals]

        payer {
            public_key = signer.payer.public_key
        }
    }
}

# Section 5: Outputs - Display Results
output "initialization_summary" {
    description = "Token initialization result"
    value = "Token initialized. Program ID: ${variable.program_id}"
}
```

---

## 7. Post-Deployment

### Step 1: Update Environment Files

```bash
# Update web/.env.local with deployed Program IDs
cat > web/.env.local << EOF
# Solana Network Configuration
NEXT_PUBLIC_SOLANA_NETWORK=localnet
NEXT_PUBLIC_SOLANA_RPC_ENDPOINT=http://localhost:8899

# Program IDs (deployed)
NEXT_PUBLIC_SOLANA_RWA_PROGRAM_ID=CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp
NEXT_PUBLIC_IDENTITY_REGISTRY_PROGRAM_ID=2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu
NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_PROGRAM_ID=FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD
NEXT_PUBLIC_COMPLIANCE_HOOK_PROGRAM_ID=6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS

# Development
NEXT_PUBLIC_ENABLE_DEBUG=true
EOF
```

### Step 2: Verify Frontend

```bash
cd web
npm run dev
```

Open **http://localhost:3000** and verify:
- Wallet connection works
- Network status shows "localnet"
- All pages load correctly

---

## 8. Verification

### Program Verification

```bash
# Check all deployed programs
solana program show FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD
solana program show CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp
solana program show 2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu

# List all accounts for a program
solana account CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp --output json
```

### Functional Verification

1. **Connect Wallet**: Click "Connect Wallet" → Select Phantom/Solflare
2. **Deploy Token**: Navigate to `/deploy` → Fill form → Submit
3. **Manage Token**: Navigate to `/manage` → Verify dashboard

### Tests

```bash
# Run all tests
cargo test --release
yarn test

# Expected: All tests pass (82+ Rust tests, 100+ TS tests)
```

---

## 9. Troubleshooting

### Error: "DeclaredProgramIdMismatch"

**Cause**: `declare_id!()` in code doesn't match deployed program ID

**Solution**:
```bash
# 1. Verify deployed program ID
solana program show <PROGRAM_ID>

# 2. Update declare_id!() in programs/<name>/src/lib.rs
# 3. Rebuild
anchor build

# 4. Redeploy
anchor deploy
```

### Error: "This program may not be used for executing instructions"

**Cause**: Program not deployed or ID mismatch

**Solution**:
```bash
# 1. Verify program exists
solana program show <PROGRAM_ID>

# 2. If not deployed, run deployment
txtx run deployment --environment localnet

# 3. Update txtx.yml with correct ID
```

### Error: "Insufficient SOL balance"

**Solution**:
```bash
# Start Surfpool with airdrop
surfpool start --airdrop 100000000000

# Or manually airdrop
solana airdrop 100 -u http://127.0.0.1:8899
```

### Error: "Program ID not found in environment"

**Solution**:
```bash
# Verify txtx.yml has correct environment
cat txtx.yml | grep -A 20 "environments:"

# Update Program IDs if needed
nano txtx.yml
```

---

## 10. Quick Start Commands

```bash
# Complete deployment workflow
cd solana-rwa

# 1. Build
cargo build --release

# 2. Start validator (Terminal 1)
solana-test-validator --reset

# 3. Deploy (Terminal 2)
anchor deploy

# 4. Start frontend (Terminal 3)
cd ../web
npm install
npm run dev
```

**Access**: http://localhost:3000

---

## Appendix: Alternative Deployment Methods

### Manual Deployment Steps

If txtx deployment fails, use manual steps:

```bash
# Deploy each program individually
solana program deploy target/deploy/compliance_aggregator.so \
  --program-id keys/compliance_aggregator.json

solana program deploy target/deploy/solana_rwa.so \
  --program-id keys/solana_rwa.json

solana program deploy target/deploy/identity_registry.so \
  --program-id keys/identity_registry.json
```

---

**For detailed txtx syntax reference, see `/docs/deployment/TXTX_REFERENCE.md`**
