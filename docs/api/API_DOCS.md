# AEGIS SOLANA - API Documentation

**Version:** 2.0  
**Last Updated:** 2026-12-25  
**Status:** ✅ Operational

---

## Overview

This document provides comprehensive API documentation for all AEGIS SOLANA programs. Each program exposes instructions that can be invoked via the Solana RPC or through the Anchor client.

---

## Program List

| Program | Program ID | Description |
|---------|------------|-------------|
| `solana-rwa` | See Anchor.toml | Core tokenization program |
| `identity-registry` | See Anchor.toml | KYC identity registry |
| `compliance-aggregator` | See Anchor.toml | Compliance rules engine |
| `compliance-hook` | `6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS` | Token-2022 transfer hook |
| `credential-issuer` | `51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw` | KYC/AML credential management |
| `compliance-oracle` | See Anchor.toml | OFAC/sanctions validation |
| `pyth-mock` | See Anchor.toml | Mock price feed |
| `reserve-oracle` | See Anchor.toml | Proof of reserves attestation |

---

## 1. Solana RWA Program

**Localnet ID:** `CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp`

### Instructions

#### `initialize(name, symbol, decimals, token_id)`

Create a new token state with the specified metadata.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token_state` (PDA, mut): TokenState account `[b"token", owner, token_id]`
- `owner` (signer): Token owner
- `system_program`: System program

**Arguments:**
```typescript
{
  name: string,        // Token name (max 32 chars)
  symbol: string,      // Token symbol (max 10 chars)
  decimals: u8,        // Decimal places (0-18)
  token_id: [u8; 16]   // Multi-token identifier
}
```

**Example:**
```typescript
await program.methods
  .initialize("RWA Token", "RWA", 9, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15])
  .accounts({
    payer: payer.publicKey,
    tokenState: tokenStatePDA,
    owner: owner.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

---

#### `mint(to, amount)`

Mint new tokens to a specified wallet. Must be called by an authorized agent.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts): TokenState account
- `agent` (accounts): AgentEntry account
- `agent` (signer): Must be in token.agents list
- `to` (accounts mut): Recipient BalanceEntry
- `recipient` (signer): Recipient wallet
- `system_program`: System program

**Arguments:**
```typescript
{
  to: PublicKey,
  amount: u64
}
```

**Validation:**
- Agent must be authorized
- Mint won't exceed MAX_SUPPLY

---

#### `burn(from, amount)`

Burn tokens from a specified wallet. Must be called by an authorized agent.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts): TokenState account
- `agent` (accounts): AgentEntry account
- `agent` (signer): Must be in token.agents list
- `from` (accounts mut): Source BalanceEntry
- `from_owner` (signer): Owner of from account

**Arguments:**
```typescript
{
  from: PublicKey,
  amount: u64
}
```

---

#### `transfer(from, to, amount)`

Transfer tokens between two wallets.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts): TokenState account
- `from` (accounts mut): Source BalanceEntry
- `from_owner` (signer): Owner of from account
- `to` (accounts mut): Recipient BalanceEntry
- `system_program`: System program

**Arguments:**
```typescript
{
  from: PublicKey,
  to: PublicKey,
  amount: u64
}
```

**Validation:**
- from.balance >= amount
- from not frozen
- amount > 0

---

#### `freeze_account(account)`

Freeze a wallet, preventing any transfers from it.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts): TokenState account
- `freeze_authority` (signer): Must match token.freeze_authority
- `frozen_account` (PDA, mut): FrozenEntry `[b"frozen", token, account]`
- `account` (signer): Account to freeze

---

#### `unfreeze_account(account)`

Unfreeze a previously frozen wallet.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts): TokenState account
- `freeze_authority` (signer): Must match token.freeze_authority
- `frozen_account` (accounts mut): FrozenEntry to remove
- `account` (signer): Account to unfreeze

---

#### `add_agent(agent)`

Add a new authorized agent to the token.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts mut): TokenState account
- `owner` (signer): Must match token.owner
- `agent` (PDA, mut): AgentEntry `[b"agent", token, agent]`
- `agent_account` (signer): New agent's public key

**Arguments:**
```typescript
{
  agent: PublicKey
}
```

---

#### `remove_agent()`

Remove the calling agent from the token.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts mut): TokenState account
- `agent` (accounts mut): AgentEntry to remove
- `agent` (signer): Must match calling signer

---

#### `transfer_owner(new_owner)`

Transfer ownership of the token.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts mut): TokenState account
- `owner` (signer): Current owner
- `new_owner` (signer): New owner

**Arguments:**
```typescript
{
  new_owner: PublicKey
}
```

---

#### `transfer_freeze_authority(new_authority)`

Transfer freeze authority to a new address.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `token` (accounts mut): TokenState account
- `freeze_authority` (signer): Current freeze authority
- `new_authority` (signer): New freeze authority

**Arguments:**
```typescript
{
  new_authority: PublicKey
}
```

---

## 2. Identity Registry Program

**Localnet ID:** `2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu`

### Instructions

#### `initialize()`

Initialize the identity registry.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `registry` (PDA, mut): IdentityRegistryState `[b"registry"]`
- `owner` (signer): Registry administrator

---

#### `register_identity(wallet, identity)`

Register an identity for a wallet.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `registry` (accounts): IdentityRegistryState
- `identity_account` (PDA, mut): IdentityAccount `[b"identity", registry, owner]`
- `owner` (signer): Must match wallet
- `wallet` (signer): Wallet address
- `system_program`: System program

**Arguments:**
```typescript
{
  wallet: PublicKey,
  identity: PublicKey
}
```

---

#### `register_identity_with_data(wallet, name, symbol, identity_data, metadata_uri)`

Register an identity with complete profile data.

**Accounts:**
Same as `register_identity`

**Arguments:**
```typescript
{
  wallet: PublicKey,
  name: string,               // max 32 chars
  symbol: string,             // max 10 chars
  identity_data: string,      // max 64 chars
  metadata_uri: string        // max 128 chars
}
```

---

#### `update_identity(name, symbol, identity_data, metadata_uri)`

Update existing identity profile.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `registry` (accounts): IdentityRegistryState
- `identity_account` (accounts mut): IdentityAccount to update
- `owner` (signer): Must match identity owner or be registry admin

**Arguments:**
```typescript
{
  name: string,
  symbol: string,
  identity_data: string,
  metadata_uri: string
}
```

---

#### `remove_identity()`

Remove identity registration.

**Accounts:**
- `payer` (signer, mut): Payer for rent (receives rent)
- `registry` (accounts): IdentityRegistryState
- `identity_account` (accounts mut): IdentityAccount to remove
- `owner` (signer): Identity owner

---

## 3. Compliance Aggregator Program

**Localnet ID:** `FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD`

### Instructions

#### `initialize()`

Initialize the compliance aggregator.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `aggregator` (PDA, mut): AggregatorState `[b"aggregator"]`
- `owner` (signer): Administrator

---

#### `add_module(token, module)`

Add a compliance module to a token.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `aggregator` (accounts): AggregatorState
- `token_compliance` (PDA, mut): TokenComplianceAccount `[b"compliance", aggregator, token]`
- `owner` (signer): Must match aggregator.owner

**Arguments:**
```typescript
{
  token: PublicKey,
  module: PublicKey
}
```

---

#### `add_module_to_existing(module)`

Add a module to an existing TokenComplianceAccount.

**Accounts:**
Same as `add_module`

**Arguments:**
```typescript
{
  module: PublicKey
}
```

---

#### `remove_module(module)`

Remove a compliance module from a token.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `aggregator` (accounts): AggregatorState
- `token_compliance` (accounts mut): TokenComplianceAccount
- `owner` (signer): Must match aggregator.owner

**Arguments:**
```typescript
{
  module: PublicKey
}
```

**Note:** Uses swap-and-pop for efficiency.

---

#### `can_transfer(token, sender, recipient, amount)`

Check if a transfer would comply with all active modules.

**Accounts:**
- `token` (public): Token to check
- Multiple module accounts (dynamic based on modules list)

**Arguments:**
```typescript
{
  token: PublicKey,
  sender: PublicKey,
  recipient: PublicKey,
  amount: u64
}
```

**Returns:**
```typescript
{
  compliant: boolean,
  reason: string
}
```

---

## 4. Compliance Hook Program

**Localnet ID:** `6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS`

### Instructions

#### `initialize()`

Initialize the compliance hook config.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `config` (PDA, init): ConfigAccount `[b"config"]`
- `authority` (signer): Admin authority
- `system_program`: System program

---

#### `update_config(kyc_required, ofac_check, max_transfer_amount)`

Update compliance configuration.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `config` (accounts mut): ConfigAccount
- `authority` (signer): Must match config.authority

**Arguments:**
```typescript
{
  kyc_required: boolean,
  ofac_check: boolean,
  max_transfer_amount: Option<u64>
}
```

---

#### `emergency_pause(reason)`

Immediately pause all transfers.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `config` (accounts mut): ConfigAccount
- `authority` (signer): Must match config.authority

**Arguments:**
```typescript
{
  reason: string  // max 64 bytes
}
```

---

#### `emergency_unpause()`

Resume transfers after emergency pause.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `config` (accounts mut): ConfigAccount
- `authority` (signer): Must match config.authority

---

#### `transfer_hook(source, amount, account_data)`

Automatic transfer validation called by Token-2022.

**Accounts:**
- `source` (accounts mut): Source token account
- `destination` (accounts mut): Destination token account
- `authority` (signer): Token authority
- `token_program`: Token-2022 program
- `config` (accounts): ConfigAccount

**Validation Flow:**
1. Emergency pause check
2. KYC credential verification
3. OFAC/sanctions check
4. Price validation
5. Proof of reserves validation

---

## 5. Credential Issuer Program

**Localnet ID:** `51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw`

### Instructions

#### `initialize()`

Initialize the credential issuer.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `issuer` (PDA, init): IssuerState `[b"issuer"]`
- `authority` (signer): Admin authority
- `system_program`: System program

---

#### `issue_credential(user_did, credential_type, algorithm_version, metadata, expiry_seconds)`

Issue a new credential for a user.

**Accounts:**
- `payer` (signer, mut): Payer for rent
- `issuer` (accounts): IssuerState
- `credential` (PDA, init): CredentialAccount `[b"credential", credential_hash]`
- `authority` (signer): Must match issuer.authority
- `system_program`: System program

**Arguments:**
```typescript
{
  user_did: [u8; 64],                                    // User DID
  credential_type: [u8; 16],                             // KYC_BYTES/AML_BYTES/BOTH_BYTES
  algorithm_version: [u8; 32],                           // Algorithm version
  metadata: Option<[u8; 128]>,                           // Optional metadata
  expiry_seconds: Option<u64>                            // Optional expiry
}
```

**Credential Types:**
- `KYC_BYTES`: KYC credential (1 year default expiry)
- `AML_BYTES`: AML credential (2 year default expiry)
- `BOTH_BYTES`: Combined credentials

---

#### `verify_credential(credential)`

Verify a credential is valid and active.

**Accounts:**
- `credential` (accounts): CredentialAccount to verify

**Returns:**
- Credential validity status
- Expiry information

---

## 6. Compliance Oracle Program (OFAC)

### Instructions

#### `check_ofac(address)`

Check if an address is on the sanctions list.

**Accounts:**
- `sanctions_list`: List of sanctioned addresses

**Arguments:**
```typescript
{
  address: PublicKey
}
```

**Returns:**
```typescript
{
  is_sanctioned: boolean
}
```

---

## 7. Pyth Mock Program

### Instructions

#### `update_price_feed(update_key, price)`

Update mock price feed data.

**Accounts:**
- `update_authority` (signer): Update authority
- `price_feed`: Price feed account

---

## 8. Reserve Oracle Program

### Instructions

#### `validate_attestation(token, signature_set)`

Validate proof of reserves attestation.

**Accounts:**
- `token` (accounts): Token to validate
- `signature_set`: Multi-signature attestation

---

## Error Codes

### Common Errors

| Code | Error | Description |
|------|-------|-------------|
| 500 | Unauthorized | Invalid signer or authority |
| 501 | InsufficientBalance | Token balance too low |
| 502 | AccountFrozen | Account is frozen |
| 503 | InvalidAmount | Zero or invalid amount |
| 504 | MaxSupplyExceeded | Mint exceeds MAX_SUPPLY |
| 505 | DuplicateAgent | Agent already registered |
| 506 | ModuleNotFound | Compliance module not found |
| 507 | ComplianceViolation | Transfer blocked by compliance |
| 508 | EmergencyPaused | Transfers halted |
| 509 | InvalidCredential | KYC/AML credential invalid |
| 510 | WalletMismatch | Wallet doesn't match owner |
| 511 | StringTooLong | String exceeds max length |
| 512 | AlreadyRegistered | Identity already registered |
| 513 | NotRegistered | Identity not registered |

---

## TypeScript Client

### Initialize Anchor Client

```typescript
import { Program, AnchorProvider, Wallet } from "@project/anchor";
import { PublicKey } from "@solana/web3.js";

const provider = AnchorProvider.local();
const program = new Program<IDL>(idl, provider);

// Get PDA
const [tokenStatePDA] = PublicKey.findProgramAddressSync(
  [Buffer.from("token"), owner.publicKey.toBuffer(), tokenId],
  program.programId
);
```

### Example: Deploy Token

```typescript
async function deployToken(
  program: Program,
  owner: Keypair,
  tokenName: string,
  tokenSymbol: string,
  decimals: number,
  tokenId: string
) {
  const tokenIdBytes = Buffer.from(tokenId, "utf8").padEnd(16, "\0").slice(0, 16);
  
  const [tokenStatePDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("token"), owner.publicKey.toBuffer(), tokenIdBytes],
    program.programId
  );

  const tx = await program.methods
    .initialize(tokenName, tokenSymbol, decimals, tokenIdBytes)
    .accounts({
      payer: owner.publicKey,
      tokenState: tokenStatePDA,
      owner: owner.publicKey,
      systemProgram: SYSTEM_PROGRAM_ID,
    })
    .signers([owner])
    .rpc();

  return { signature: tx, tokenState: tokenStatePDA };
}
```

---

## Web Client Hooks

### useTokenActions

```typescript
import { useTokenActions } from "@/hooks/useTokenActions";

function MyComponent() {
  const { initialize, mint, burn, transfer } = useTokenActions();

  async function handleDeploy() {
    await initialize("RWA Token", "RWA", 9, "my-token-id");
  }

  return <button onClick={handleDeploy}>Deploy Token</button>;
}
```

### useComplianceActions

```typescript
import { useComplianceActions } from "@/hooks/useComplianceActions";

function ComplianceManager() {
  const { initialize, addModule, canTransfer } = useComplianceActions();

  async function setupCompliance() {
    await initialize();
    await addModule(TOKEN_ADDRESS, COMPLIANCE_MODULE_ADDRESS);
  }

  return <button onClick={setupCompliance}>Setup Compliance</button>;
}
```

---

**For detailed implementation examples, see the webhook source files in `web/src/anchor/` and `web/src/hooks/`.**
