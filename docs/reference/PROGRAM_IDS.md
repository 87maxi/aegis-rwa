# Program IDs Reference - AEGIS SOLANA

**Last Updated:** 2026-12-25  
**Status:** ✅ Operational

---

## Overview

This document contains all program IDs for AEGIS SOLANA across different environments.

**Important:** Program IDs are generated during deployment and may change between environments. Always verify against your current deployment.

---

## Localnet (Surfpool)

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

### Verifying Localnet IDs

```bash
# Verify program exists
solana program show FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD \
  --url http://127.0.0.1:8899

# List all accounts for program
solana account CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp \
  --url http://127.0.0.1:8899 --output json
```

---

## Devnet

Program IDs on devnet are generated fresh with each deployment.

```bash
# Get current devnet program IDs
solana program show <PROGRAM_ID> --url https://api.devnet.solana.com
```

### Anchor.toml Configuration

```toml
[programs.devnet]
compliance_aggregator = "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
compliance_hook = "6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS"
compliance_oracle = "2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa"
credential_issuer = "51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw"
identity_registry = "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
pyth_mock = "5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU"
reserve_oracle = "66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc"
solana_rwa = "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
```

---

## Mainnet-Beta

**NOTE:** Mainnet-beta deployment requires careful planning and coordination. Program IDs should be explicitly set before deployment.

### Pre-Deployment Checklist

- [ ] Audit complete and approved
- [ ] Program IDs reserved and documented
- [ ] Migration plan prepared
- [ ] Frontend configuration updated
- [ ] Wallet/Provider support tested

---

## Program Details

### 1. solana-rwa

**Purpose:** Main tokenization program with balance management, supply control, freeze/unfreeze, and agent authorization.

**Primary Instructions:**
- `initialize(name, symbol, decimals, token_id)`
- `mint(to, amount)`
- `burn(from, amount)`
- `transfer(from, to, amount)`
- `freeze_account(account)`
- `unfreeze_account(account)`
- `add_agent(agent)`
- `remove_agent()`

**Data Models:**
- `TokenState` - Main token state
- `BalanceEntry` - Per-wallet balance
- `FrozenEntry` - Freeze state
- `AgentEntry` - Agent registry

---

### 2. identity-registry

**Purpose:** On-chain registry for KYC identities with profile data.

**Primary Instructions:**
- `initialize()`
- `register_identity(wallet, identity)`
- `register_identity_with_data(wallet, name, symbol, identity_data, metadata_uri)`
- `update_identity(name, symbol, identity_data, metadata_uri)`
- `remove_identity()`

**Data Models:**
- `IdentityRegistryState` - Global registry state
- `IdentityAccount` - Individual identity

---

### 3. compliance-aggregator

**Purpose:** Modular compliance rules engine for validating transfers.

**Primary Instructions:**
- `initialize()`
- `add_module(token, module)`
- `add_module_to_existing(module)`
- `remove_module(module)`
- `can_transfer(token, sender, recipient, amount)`

**Data Models:**
- `AggregatorState` - Global aggregator state
- `TokenComplianceAccount` - Token-specific compliance

---

### 4. compliance-hook

**Purpose:** Token-2022 transfer hook for automatic compliance validation.

**Primary Instructions:**
- `initialize()`
- `update_config(kyc_required, ofac_check, max_transfer_amount)`
- `emergency_pause(reason)`
- `emergency_unpause()`
- `transfer_hook(source, amount, account_data)`

**Data Models:**
- `ConfigAccount` - Compliance configuration

---

### 5. credential-issuer

**Purpose:** KYC/AML credential issuance and verification.

**Primary Instructions:**
- `initialize()`
- `issue_credential(user_did, credential_type, algorithm_version, metadata, expiry_seconds)`
- `verify_credential(credential)`

**Credential Types:**
- `KYC_BYTES` - KYC credential (1 year)
- `AML_BYTES` - AML credential (2 years)
- `BOTH_BYTES` - Combined

---

### 6. compliance-oracle

**Purpose:** OFAC/sanctions list validation.

**Primary Instructions:**
- `check_ofac(address)`
- `update_sanctions_list(sanctioned_addresses)`

---

### 7. pyth-mock

**Purpose:** Mock price feed for testing.

**Primary Instructions:**
- `update_price_feed(update_key, price)`

---

### 8. reserve-oracle

**Purpose:** Proof of reserves attestation validation.

**Primary Instructions:**
- `validate_attestation(token, signature_set)`

---

## Environment Configuration

### txtx.yml

```yaml
environments:
  localnet:
    network_id: localnet
    rpc_api_url: http://127.0.0.1:8899
    solana_rwa_program_id: "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
    identity_registry_program_id: "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
    compliance_aggregator_program_id: "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
    compliance_hook_program_id: "6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS"
    credential_issuer_program_id: "51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw"
    compliance_oracle_program_id: "2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa"
    pyth_mock_program_id: "5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU"
    reserve_oracle_program_id: "66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc"
```

### Frontend .env.local

```env
NEXT_PUBLIC_SOLANA_RWA_PROGRAM_ID=CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp
NEXT_PUBLIC_IDENTITY_REGISTRY_PROGRAM_ID=2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu
NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_PROGRAM_ID=FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD
NEXT_PUBLIC_COMPLIANCE_HOOK_PROGRAM_ID=6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS
NEXT_PUBLIC_CREDENTIAL_ISSUER_PROGRAM_ID=51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw
NEXT_PUBLIC_COMPLIANCE_ORACLE_PROGRAM_ID=2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa
NEXT_PUBLIC_PYTH_MOCK_PROGRAM_ID=5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU
NEXT_PUBLIC_RESERVE_ORACLE_PROGRAM_ID=66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc
```

---

## Program ID Consistency

All program IDs must be consistent across:

```
┌─────────────────────────────────────────────────────────────────┐
│                    PROGRAM ID CONSISTENCY                       │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  1. declare_id!() → src/lib.rs                                 │
│         ↓ MUST MATCH ↓                                          │
│  2. [programs.localnet] → Anchor.toml                          │
│         ↓ MUST MATCH ↓                                          │
│  3. txtx.yml environments                                      │
│         ↓ MUST MATCH ↓                                          │
│  4. Deployed program on blockchain                             │
│         ↓ MUST MATCH ↓                                          │
│  5. Frontend .env files                                        │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## Verification Commands

### Check Program Details

```bash
# Get program info
solana program show <PROGRAM_ID> --url <RPC_URL>

# Get program accounts
solana account <PROGRAM_ID> --output json --url <RPC_URL>

# Get program authority
solana program show <PROGRAM_ID> --authority --url <RPC_URL>
```

### Verify Consistency

```bash
# Check all program IDs match
echo "Verifying program ID consistency..."
grep -r "declare_id!" programs/*/src/lib.rs
echo "---"
grep -A 20 "\[programs.localnet\]" Anchor.toml
echo "---"
grep "program_id" txtx.yml
```

---

## Updating Program IDs

### After New Deployment

1. Update `Anchor.toml`:
```toml
[programs.localnet]
solana_rwa = "NEW_DEPLOYED_ID"
```

2. Update `txtx.yml`:
```yaml
environments:
  localnet:
    solana_rwa_program_id: "NEW_DEPLOYED_ID"
```

3. Update Frontend:
```env
NEXT_PUBLIC_SOLANA_RWA_PROGRAM_ID=NEW_DEPLOYED_ID
```

4. Verify deployment:
```bash
solana program show NEW_DEPLOYED_ID --url http://127.0.0.1:8899
```

---

## Migration Notes

### From Previous Versions

If migrating from previous deployment:

1. Backup current program states
2. Deploy new program IDs
3. Migrate data if necessary
4. Update all configuration files
5. Test thoroughly before production use

---

**For deployment instructions, see [deployment/DEPLOYMENT.md](deployment/DEPLOYMENT.md)**

**For API reference, see [api/API_DOCS.md](api/API_DOCS.md)**
