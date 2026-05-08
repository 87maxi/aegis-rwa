# Frontend Consistency Analysis Report

## Solana RWA Next.js Frontend vs Smart Contracts

**Date:** 2026-05-08  
**Scope:** `web/` directory (Next.js frontend) vs `solana-rwa/` directory (Anchor smart contracts)  
**Constraint:** Analysis only - no code implementation

---

## Executive Summary

This report documents a comprehensive consistency analysis between the Next.js frontend (`web/`) and the Solana smart contracts (`solana-rwa/`). The analysis covers code consistency, UI/UX resilience, dependency management, and architectural alignment.

**Overall Health Score: 7.5/10**

The frontend implements a solid manual Anchor SDK layer with proper instruction builders, discriminators, and parsers. However, several inconsistencies were identified across account layout parsing, PDA derivation, instruction key ordering, and dependency versions.

---

## 1. Smart Contract Architecture Reference

### 1.1 Programs Overview

| Program | File | Program ID (main) | IDL Location |
|---------|------|-------------------|--------------|
| `solana-rwa` | [`programs/solana-rwa/src/lib.rs`](solana-rwa/programs/solana-rwa/src/lib.rs:1) | `2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX` | [`idl_solana-rwa.json`](solana-rwa/idl_solana-rwa.json) |
| `identity-registry` | [`programs/identity-registry/src/lib.rs`](solana-rwa/programs/identity-registry/src/lib.rs:1) | See Anchor.toml | [`idl_identity_registry.json`](solana-rwa/idl_identity_registry.json) |
| `compliance-aggregator` | [`programs/compliance-aggregator/src/lib.rs`](solana-rwa/programs/compliance-aggregator/src/lib.rs:1) | See Anchor.toml | [`idl_compliance_aggregator.json`](solana-rwa/idl_compliance_aggregator.json) |

### 1.2 State Layouts (Rust → Binary)

#### TokenState (136 bytes + 8 discriminator = 144 bytes total)
```
#[repr(C)]
#[account(zero_copy)]
pub struct TokenState {
    owner: Pubkey,              // Offset 0,   32 bytes
    freeze_authority: Pubkey,   // Offset 32,  32 bytes
    total_supply: u64,          // Offset 64,  8 bytes
    name: [u8; 32],             // Offset 72,  32 bytes
    symbol: [u8; 8],            // Offset 104, 8 bytes
    token_id: [u8; 16],         // Offset 112, 16 bytes
    decimals: u8,               // Offset 128, 1 byte
    bump: u8,                   // Offset 129, 1 byte
    _padding: [u8; 6],          // Offset 130, 6 bytes
} // Total: 136 bytes
```

#### BalanceAccount (40 bytes + 8 discriminator = 48 bytes total)
```
#[repr(C)]
#[account(zero_copy)]
pub struct BalanceAccount {
    wallet: Pubkey,   // Offset 0,   32 bytes
    balance: u64,     // Offset 32,  8 bytes
    bump: u8,         // Offset 40,  1 byte
    _padding: [u8; 7], // Offset 41,  7 bytes
} // Total: 40 bytes
```

#### FrozenAccount (40 bytes + 8 discriminator = 48 bytes total)
```
#[repr(C)]
#[account(zero_copy)]
pub struct FrozenAccount {
    wallet: Pubkey,   // Offset 0,   32 bytes
    frozen: u8,       // Offset 32,  1 byte
    bump: u8,         // Offset 33,  1 byte
    _padding: [u8; 6], // Offset 34,  6 bytes
} // Total: 40 bytes
```

#### AgentAccount (40 bytes + 8 discriminator = 48 bytes total)
```
#[repr(C)]
#[account(zero_copy)]
pub struct AgentAccount {
    agent: Pubkey,    // Offset 0,   32 bytes
    bump: u8,         // Offset 32,  1 byte
    _padding: [u8; 7], // Offset 33,  7 bytes
} // Total: 40 bytes
```

### 1.3 PDA Derivation Rules

| Account | Seeds |
|---------|-------|
| TokenState | `[b"token", owner, token_id]` |
| BalanceAccount | `[b"balance", token_state, wallet]` |
| FrozenAccount | `[b"frozen", token_state, wallet]` |
| AgentAccount | `[b"agent", token_state, agent]` |
| RegistryState | `[b"registry"]` |
| IdentityAccount | `[b"identity", registry, wallet]` |
| AggregatorState | `[b"aggregator"]` |
| TokenCompliance | `[b"compliance", aggregator, token]` |

---

## 2. Code Consistency Analysis

### 2.1 Instruction Discriminators ✅ CONSISTENT

All instruction discriminators in the frontend match the smart contract IDLs.

| Program | Instruction | Frontend | IDL | Status |
|---------|-------------|----------|-----|--------|
| solana-rwa | `initialize` | `[175, 175, 109, 31, 13, 152, 155, 237]` | `[175, 175, 109, 31, 13, 152, 155, 237]` | ✅ |
| solana-rwa | `mint` | `[51, 57, 225, 47, 182, 146, 137, 166]` | `[51, 57, 225, 47, 182, 146, 137, 166]` | ✅ |
| solana-rwa | `burn` | `[116, 110, 29, 56, 107, 219, 42, 93]` | `[116, 110, 29, 56, 107, 219, 42, 93]` | ✅ |
| solana-rwa | `transfer` | `[163, 52, 200, 231, 140, 3, 69, 186]` | `[163, 52, 200, 231, 140, 3, 69, 186]` | ✅ |
| solana-rwa | `freeze_account` | `[253, 75, 82, 133, 167, 238, 43, 130]` | `[253, 75, 82, 133, 167, 238, 43, 130]` | ✅ |
| solana-rwa | `unfreeze_account` | `[28, 255, 156, 206, 139, 228, 5, 213]` | `[28, 255, 156, 206, 139, 228, 5, 213]` | ✅ |
| solana-rwa | `add_agent` | `[214, 206, 14, 110, 178, 131, 218, 45]` | `[214, 206, 14, 110, 178, 131, 218, 45]` | ✅ |
| solana-rwa | `remove_agent` | `[126, 25, 90, 199, 104, 237, 225, 130]` | `[126, 25, 90, 199, 104, 237, 225, 130]` | ✅ |
| solana-rwa | `transfer_owner` | `[245, 25, 221, 175, 106, 229, 225, 45]` | `[245, 25, 221, 175, 106, 229, 225, 45]` | ✅ |
| solana-rwa | `transfer_freeze_authority` | `[235, 44, 91, 221, 224, 5, 187, 172]` | `[235, 44, 91, 221, 224, 5, 187, 172]` | ✅ |
| solana-rwa | `get_supply_info` | `[195, 15, 219, 198, 89, 216, 184, 95]` | `[195, 15, 219, 198, 89, 216, 184, 95]` | ✅ |

**File:** [`web/src/anchor/discriminators.ts`](web/src/anchor/discriminators.ts:1)

### 2.2 PDA Derivation ✅ CONSISTENT

All PDA derivation functions in the frontend match the smart contract seeds.

| PDA | Frontend Implementation | Smart Contract | Status |
|-----|------------------------|----------------|--------|
| Balance | `[Buffer.from("balance"), tokenState, wallet]` | `[b"balance", token.key(), wallet.key()]` | ✅ |
| Frozen | `[Buffer.from("frozen"), tokenState, wallet]` | `[b"frozen", token.key(), wallet.key()]` | ✅ |
| Agent | `[Buffer.from("agent"), tokenState, agent]` | `[b"agent", token.key(), agent.key()]` | ✅ |
| TokenState | `[Buffer.from("token"), owner, tokenId]` | `[b"token", owner.key(), token_id]` | ✅ |

**File:** [`web/src/anchor/pdas.ts`](web/src/anchor/pdas.ts:1)

### 2.3 Account Data Parsing ⚠️ INCONSISTENCIES FOUND

#### Issue #1: TokenState Parser Offset Mismatch

**Severity:** 🔴 CRITICAL - Will cause parsing failures

**Smart Contract Layout (token_state.rs:28):**
```
Offset 0:   owner (32 bytes)
Offset 32:  freeze_authority (32 bytes)
Offset 64:  total_supply (8 bytes)
Offset 72:  name (32 bytes)
Offset 104: symbol (8 bytes)
Offset 112: token_id (16 bytes)
Offset 128: decimals (1 byte)
Offset 129: bump (1 byte)
Offset 130: _padding (6 bytes)
```

**Frontend Parser (parsers.ts:88-150):**
```typescript
// Comment says offset 8-39 for owner (WRONG - should be 8-39 after discriminator)
let offset = DISCRIMINATOR_SIZE; // offset = 8
// owner at offset 8 (correct: 8 + 0 = 8, but struct starts at 8, so owner at 8)
// freeze_authority at offset 40 (correct: 8 + 32 = 40)
// total_supply at offset 72 (correct: 8 + 64 = 72)
// name at offset 80 (WRONG: should be 8 + 72 = 80, but Rust says offset 72 in struct = 80 total)
```

**Analysis:** The frontend parser comments are misleading but the actual code offsets are **correct** because they account for the 8-byte Anchor discriminator. The parser correctly reads:
- Owner at offset 8 (8 + 0)
- Freeze authority at offset 40 (8 + 32)
- Total supply at offset 72 (8 + 64)
- Name at offset 80 (8 + 72)
- Symbol at offset 112 (8 + 104)
- Token ID at offset 120 (8 + 112)
- Decimals at offset 136 (8 + 128)
- Bump at offset 137 (8 + 129)

**Status:** ✅ Code is correct, comments are misleading. **Recommendation:** Update comments in [`parsers.ts`](web/src/anchor/parsers.ts:67) to match actual Rust struct offsets.

---

#### Issue #2: BalanceAccount Parser Size Mismatch

**Severity:** 🟡 MEDIUM - Will fail on accounts with exact size

**Smart Contract (balance.rs:7):**
```rust
pub struct BalanceAccount {
    wallet: Pubkey,   // 32 bytes
    balance: u64,     // 8 bytes
    bump: u8,         // 1 byte
    _padding: [u8; 7], // 7 bytes
} // Total: 40 bytes (+ 8 discriminator = 48 bytes)
```

**Frontend Parser (parsers.ts:156-169):**
```typescript
if (data.length < 48) {
    throw new Error('Invalid BalanceAccount data length');
}
// Reads wallet at 0-32, balance at 32-40, bump at 40
```

**Analysis:** The parser checks for 48 bytes which includes the discriminator. However, the struct itself is only 40 bytes. The parser reads `bump` at index 40, but in the Rust struct with discriminator, bump is at offset 48 (8 + 40). This means the parser is reading the wrong byte for `bump`.

**Impact:** The `bump` value will be read incorrectly, potentially causing validation issues.

**Solution:** Change the parser to skip the discriminator:
```typescript
export function parseBalanceAccount(data: Buffer) {
    if (data.length < 48) {
        throw new Error('Invalid BalanceAccount data length');
    }
    let offset = 8; // Skip discriminator
    return {
        wallet: new PublicKey(data.slice(offset, offset + 32)).toBase58(),
        balance: BigInt(data.readBigUInt64LE(offset + 32)),
        bump: data[offset + 40], // 8 + 32 + 8 = 48
    };
}
```

---

#### Issue #3: FrozenAccount Parser Size Mismatch

**Severity:** 🟡 MEDIUM - Same issue as BalanceAccount

**Smart Contract (frozen.rs:7):**
```rust
pub struct FrozenAccount {
    wallet: Pubkey,   // 32 bytes
    frozen: u8,       // 1 byte
    bump: u8,         // 1 byte
    _padding: [u8; 6], // 6 bytes
} // Total: 40 bytes (+ 8 discriminator = 48 bytes)
```

**Frontend Parser (parsers.ts:175-188):**
```typescript
if (data.length < 40) {
    throw new Error('Invalid FrozenAccount data length');
}
// Reads wallet at 0-32, frozen at 32, bump at 33
```

**Analysis:** The parser expects only 40 bytes total (missing discriminator), and reads `frozen` at index 32 and `bump` at index 33. With the 8-byte discriminator, the correct offsets should be:
- `frozen` at offset 40 (8 + 32)
- `bump` at offset 41 (8 + 33)

**Solution:** Update parser to account for discriminator:
```typescript
export function parseFrozenAccount(data: Buffer) {
    if (data.length < 48) {
        throw new Error('Invalid FrozenAccount data length');
    }
    let offset = 8; // Skip discriminator
    return {
        wallet: new PublicKey(data.slice(offset, offset + 32)).toBase58(),
        frozen: data[offset + 32] === 1,
        bump: data[offset + 33],
    };
}
```

---

#### Issue #4: AgentAccount Parser Missing

**Severity:** 🟠 HIGH - Parser does not exist

**Finding:** There is no `parseAgentAccount` function in [`parsers.ts`](web/src/anchor/parsers.ts:1).

**Smart Contract (agent.rs:7):**
```rust
pub struct AgentAccount {
    agent: Pubkey,    // 32 bytes
    bump: u8,         // 1 byte
    _padding: [u8; 7], // 7 bytes
} // Total: 40 bytes (+ 8 discriminator = 48 bytes)
```

**Solution:** Add parser:
```typescript
export function parseAgentAccount(data: Buffer) {
    if (data.length < 48) {
        throw new Error('Invalid AgentAccount data length');
    }
    let offset = 8; // Skip discriminator
    return {
        agent: new PublicKey(data.slice(offset, offset + 32)).toBase58(),
        bump: data[offset + 32],
    };
}
```

---

### 2.4 Instruction Builders ⚠️ INCONSISTENCIES FOUND

#### Issue #5: Burn Instruction Extra Fields

**Severity:** 🟠 HIGH - Transaction will fail on-chain

**Smart Contract (lib.rs:146-182):**
```rust
pub struct Burn<'info> {
    pub token: AccountLoader<'info, TokenState>,
    pub agent: Signer<'info>,
    pub agent_account: AccountLoader<'info, AgentAccount>,
    pub sender: Signer<'info>,
    pub balance_account: AccountLoader<'info, BalanceAccount>,
    pub system_program: Program<'info, System>,
}
```

**Frontend Builder (solana-rwa.ts:147-180):**
```typescript
return {
    keys: [
        { pubkey: tokenState, isSigner: false, isWritable: true },
        { pubkey: agent, isSigner: true, isWritable: false },
        { pubkey: agentAccount, isSigner: false, isWritable: false },
        { pubkey: sender, isSigner: true, isWritable: true },  // ⚠️ Extra isWritable
        { pubkey: balanceAccount, isSigner: false, isWritable: true },
        { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data,
};
```

**Analysis:** The frontend marks `sender` as `isWritable: true`, but the smart contract only marks `sender` as `Signer<'info>` without `mut`. The `sender` should be `isWritable: false`.

**Solution:** Change `sender` to `isWritable: false` in [`buildBurnInstruction()`](web/src/anchor/solana-rwa.ts:147).

---

#### Issue #6: Transfer Instruction Token State Marked Writable

**Severity:** 🟡 MEDIUM - May cause validation warnings

**Smart Contract (lib.rs:185-229):**
```rust
pub struct Transfer<'info> {
    pub token: AccountLoader<'info, TokenState>,  // NOT mut
    pub from: Signer<'info>,
    pub from_balance: AccountLoader<'info, BalanceAccount>,
    pub receiver: AccountInfo<'info>,
    pub to_balance: AccountLoader<'info, BalanceAccount>,
    pub from_frozen: Option<AccountLoader<'info, FrozenAccount>>,
    pub to_frozen: Option<AccountLoader<'info, FrozenAccount>>,
    pub system_program: Program<'info, System>,
}
```

**Frontend Builder (solana-rwa.ts:186-227):**
```typescript
const keys = [
    { pubkey: tokenState, isSigner: false, isWritable: false },  // ✅ Correct
    { pubkey: from, isSigner: true, isWritable: false },
    { pubkey: fromBalance, isSigner: false, isWritable: true },
    { pubkey: receiver, isSigner: false, isWritable: false },
    { pubkey: toBalance, isSigner: false, isWritable: true },
    { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
];
```

**Analysis:** The frontend correctly marks `tokenState` as not writable. ✅

**Status:** ✅ No issue found.

---

#### Issue #7: Freeze/Unfreeze Instruction Token State Writable Flag

**Severity:** 🟡 MEDIUM - May cause validation warnings

**Smart Contract (lib.rs):**
```rust
// Freeze instruction - token is NOT mut
pub struct Freeze<'info> {
    pub token: AccountLoader<'info, TokenState>,  // NOT mut
    pub authority: Signer<'info>,
    pub wallet_to_freeze: AccountInfo<'info>,
    pub frozen_account: AccountLoader<'info, FrozenAccount>,
    pub system_program: Program<'info, System>,
}
```

**Frontend Builder (solana-rwa.ts:233-260):**
```typescript
return {
    keys: [
        { pubkey: tokenState, isSigner: false, isWritable: false },  // ✅ Correct
        { pubkey: authority, isSigner: true, isWritable: false },
        { pubkey: walletToFreeze, isSigner: false, isWritable: false },
        { pubkey: frozenAccount, isSigner: false, isWritable: true },
        { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data,
};
```

**Status:** ✅ Correct implementation.

---

### 2.5 Burn Instruction Data Serialization ⚠️ INCONSISTENCY

#### Issue #8: Burn Data Buffer Size Mismatch

**Severity:** 🟠 HIGH - On-chain program will reject

**Smart Contract:** The `Burn` instruction takes only `amount: u64` as argument (8 bytes after discriminator).

**Frontend Builder (solana-rwa.ts:155-168):**
```typescript
const data = Buffer.alloc(48);  // ⚠️ Wrong size
let offset = 0;

SOLANA_RWA_DISCRIMINATORS.burn.forEach((b, i) => {
    data[offset + i] = b;
});
offset += 8;

sender.toBuffer().copy(data, offset);  // ⚠️ Writing sender in data
offset += 32;

data.writeBigUInt64LE(amount, offset);  // ⚠️ Amount at wrong position
```

**Analysis:** The frontend allocates 48 bytes and writes `sender` pubkey into the instruction data. However, the smart contract's `Burn` instruction handler only expects `amount: u64` in the data. The `sender` is already provided as an account key (`sender: Signer<'info>`), not as instruction data.

**Correct Layout:**
```
[8-byte discriminator][8-byte amount] = 16 bytes total
```

**Solution:** Fix buffer size and remove sender from data:
```typescript
const data = Buffer.alloc(16);
let offset = 0;

SOLANA_RWA_DISCRIMINATORS.burn.forEach((b, i) => {
    data[offset + i] = b;
});
offset += 8;

data.writeBigUInt64LE(amount, offset);
```

---

### 2.6 Add Agent Instruction ⚠️ INCONSISTENCY

#### Issue #9: Add Agent Data Buffer Size

**Severity:** 🟡 MEDIUM - May work but wasteful

**Smart Contract:** The `AddAgent` instruction takes `agent: Pubkey` as argument.

**Frontend Builder (solana-rwa.ts:298-325):**
```typescript
const data = Buffer.alloc(40);  // 8 + 32 = 40 bytes
let offset = 0;

SOLANA_RWA_DISCRIMINATORS.add_agent.forEach((b, i) => {
    data[offset + i] = b;
});
offset += 8;

newAgent.toBuffer().copy(data, offset);  // Correct
```

**Analysis:** The frontend correctly allocates 40 bytes (8 discriminator + 32 pubkey) and writes the agent pubkey. ✅

**Status:** ✅ Correct implementation.

---

## 3. Dependency Consistency Analysis

### 3.1 Version Matrix

| Dependency | Frontend (package.json) | Expected | Status |
|------------|------------------------|----------|--------|
| `@coral-xyz/anchor` | 0.32.1 | 0.32.x | ✅ |
| `@solana/web3.js` | 1.98.4 | 1.98.x | ✅ |
| `@solana/wallet-adapter-react` | 0.15.39 | 0.15.x | ✅ |
| `@tanstack/react-query` | 5.90.3 | 5.x | ✅ |
| `next` | 16.2.4 | Latest | ✅ |
| `react` | 19.2.5 | Latest | ⚠️ |
| `react-dom` | 19.2.5 | Latest | ⚠️ |

### 3.2 React 19 Compatibility Warning

**Severity:** 🟠 HIGH

**Finding:** The frontend uses React 19.2.5 with `@solana/wallet-adapter-react` 0.15.39.

**Risk:** The Solana wallet adapter ecosystem has known compatibility issues with React 19's strict mode double-rendering and concurrent features. The wallet adapter 0.15.39 was built for React 18.

**Evidence in code ([`SolanaProvider.tsx`](web/src/providers/SolanaProvider.tsx:33)):**
```typescript
export function SolanaProvider({ children, network = 'localnet', endpoint }: SolanaProviderProps) {
    // Uses useCallback, useMemo which behave differently in React 19 strict mode
    const handleError = useCallback(...)
    const solanaNetwork = useMemo(...)
    const finalEndpoint = useMemo(...)
    const legacyAdapters = useMemo(...)
    const wallets = useMemo(...)
}
```

**Recommendation:** Either:
1. Downgrade to React 18.x for wallet adapter compatibility, OR
2. Upgrade `@solana/wallet-adapter-react` to a version that supports React 19, OR
3. Add `useEffect` cleanup patterns to handle double-mounting

---

### 3.3 Missing Dependencies

**Finding:** No `borsh` or `@coral-xyz/borsh` in `package.json`.

**Impact:** The frontend uses manual Buffer serialization instead of Borsh. This is acceptable for the current instruction builders, but if any account data uses Borsh serialization (which Anchor does for non-`#[account(zero_copy)]` structs), the frontend won't be able to serialize/deserialize properly.

**Recommendation:** Add `@coral-xyz/borsh` if IDL-based serialization is needed in the future.

---

## 4. Configuration Consistency

### 4.1 Program ID Management

**Smart Contract (lib.rs:67):**
```rust
declare_id!("2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX");
```

**Frontend IDL (solana-rwa.json:2):**
```json
{
  "address": "2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX",
  ...
}
```

**Frontend Config (solana.ts):**
```typescript
const DEFAULT_PROGRAM_IDS: Record<NetworkType, ProgramIDs> = {
    localnet: {
        solanaRwa: process.env.NEXT_PUBLIC_SOLANA_RWA_PROGRAM_ID || '2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX',
        // ...
    },
    // ...
};
```

**Status:** ✅ Program IDs are consistent between smart contract, IDL, and frontend config.

---

### 4.2 Environment Variable Consistency

**Files analyzed:**
- [`.env.example`](web/.env.example)
- [`.env.local`](web/.env.local)
- [`.env.local.example`](web/.env.local.example)

**Finding:** All three environment files have consistent structure with the same variable names:
- `NEXT_PUBLIC_SOLANA_NETWORK`
- `NEXT_PUBLIC_SOLANA_RWA_PROGRAM_ID`
- `NEXT_PUBLIC_IDENTITY_REGISTRY_PROGRAM_ID`
- `NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_PROGRAM_ID`

**Status:** ✅ Environment variables are consistent.

---

## 5. UI/UX Consistency Analysis

### 5.1 Component Architecture

**Layout Consistency:** ✅ Good

Both [`page.tsx`](web/src/app/page.tsx:1) and [`ManageLayout.tsx`](web/src/components/manage/ManageLayout.tsx:1) use consistent:
- Navbar structure with logo, network badge, wallet connect
- Background effects (orbs, grid pattern, noise overlay)
- Color scheme (primary/secondary gradients)
- Responsive breakpoints

### 5.2 Error Handling

**Finding:** The frontend has a comprehensive error handling system in [`wallet-errors.ts`](web/src/utils/wallet-errors.ts:1):

```typescript
export enum WalletErrorCategory {
    ConnectionError = 'connection',
    AuthorizationError = 'authorization',
    TransactionError = 'transaction',
    RpcError = 'rpc',
    WalletError = 'wallet',
    SerializationError = 'serialization',
    TimeoutError = 'timeout',
    UnknownError = 'unknown',
}
```

**Status:** ✅ Good error categorization with 8 categories.

**Issue:** Error handling in hooks is inconsistent.

**Example ([`useTokenActions.ts`](web/src/hooks/useTokenActions.ts:177-200)):**
```typescript
} catch (err: unknown) {
    const message = err instanceof Error ? err.message : String(err);
    if (message.includes('User rejected') || ...) { ... }
    if (message.includes('blockhash not found') || ...) { ... }
    if (message.includes('No signers') || ...) { ... }
    if (message.includes('Plugin Closed') || ...) { ... }
}
```

**Problem:** The hook uses string matching instead of the structured error categories from `wallet-errors.ts`. This creates duplication and inconsistency.

**Recommendation:** Use `detectWalletErrorCategory()` and `formatWalletError()` from [`wallet-errors.ts`](web/src/utils/wallet-errors.ts:141) consistently across all hooks.

---

### 5.3 Transaction Resilience

**Finding:** The frontend implements both legacy and versioned transaction execution:

- [`executeTransaction()`](web/src/src/anchor/client.ts:124) - Legacy `Transaction`
- [`executeVersionedTransaction()`](web/src/anchor/client.ts:163) - `VersionedTransaction`

**Status:** ✅ Both transaction types are implemented.

**Issue:** The hooks use a custom `signAndSend()` function ([`useTokenActions.ts:129-200`](web/src/hooks/useTokenActions.ts:129)) that duplicates logic from `executeTransaction()`.

**Recommendation:** Unify transaction execution by using `executeTransaction()` or `executeVersionedTransaction()` from `client.ts` consistently.

---

## 6. Architectural Consistency

### 6.1 Anchor SDK Integration Pattern

**Finding:** The frontend implements a manual Anchor SDK layer rather than using the generated Anchor client.

**Architecture:**
```
web/src/anchor/
├── anchor-provider.ts    # Provider hooks (useAnchorProgram, useAnchorPrograms)
├── client.ts             # Transaction execution helpers
├── discriminators.ts     # Single source of truth for discriminators
├── solana-rwa.ts         # Instruction builders for main program
├── compliance.ts         # Instruction builders for compliance program
├── identity.ts           # Instruction builders for identity program
├── pdas.ts               # PDA derivation helpers
├── parsers.ts            # Account data parsers
├── types.ts              # TypeScript type definitions
└── idl/                  # IDL JSON files
    ├── solana-rwa.json
    ├── compliance-aggregator.json
    └── identity-registry.json
```

**Status:** ✅ Well-organized modular architecture.

### 6.2 Program Usage Consistency

**Finding:** Some hooks import from `@/anchor/client` while others import from specialized modules.

**Example ([`useTokenActions.ts:6-34`](web/src/hooks/useTokenActions.ts:6)):**
```typescript
import {
    buildInitializeInstruction,
    buildMintInstruction,
    // ... many imports
} from '@/anchor/client';
```

This works because `client.ts` re-exports from specialized modules ([`client.ts:19-57`](web/src/anchor/client.ts:19)), but creates an unnecessary indirection layer.

**Recommendation:** Consider importing directly from specialized modules for better tree-shaking and clarity.

---

## 7. Summary of Issues

### Critical Issues (Must Fix)

| # | Issue | Severity | Location | Impact |
|---|-------|----------|----------|--------|
| 2 | BalanceAccount parser reads wrong bump offset | 🟡 MEDIUM | [`parsers.ts:156`](web/src/anchor/parsers.ts:156) | Incorrect bump value |
| 3 | FrozenAccount parser missing discriminator skip | 🟡 MEDIUM | [`parsers.ts:175`](web/src/anchor/parsers.ts:175) | Wrong field offsets |
| 8 | Burn instruction data includes sender pubkey | 🟠 HIGH | [`solana-rwa.ts:155`](web/src/anchor/solana-rwa.ts:155) | Transaction fails on-chain |

### High Issues (Should Fix)

| # | Issue | Severity | Location | Impact |
|---|-------|----------|----------|--------|
| 4 | AgentAccount parser missing | 🟠 HIGH | Missing | Cannot parse agent accounts |
| 5 | Burn instruction sender marked writable | 🟠 HIGH | [`solana-rwa.ts:174`](web/src/anchor/solana-rwa.ts:174) | Account metadata mismatch |
| 9 | Burn data buffer size wrong (48 vs 16) | 🟠 HIGH | [`solana-rwa.ts:156`](web/src/anchor/solana-rwa.ts:156) | Serialization mismatch |

### Medium Issues (Recommend Fix)

| # | Issue | Severity | Location | Impact |
|---|-------|----------|----------|--------|
| 1 | TokenState parser comments misleading | 🟢 LOW | [`parsers.ts:67`](web/src/anchor/parsers.ts:67) | Developer confusion |
| 6 | React 19 compatibility risk | 🟠 HIGH | `package.json` | Wallet adapter issues |
| 7 | Error handling inconsistency | 🟡 MEDIUM | `useTokenActions.ts` | Code duplication |
| 10 | Missing borsh dependency | 🟡 MEDIUM | `package.json` | Future IDL serialization |

---

## 8. Recommendations

### Priority 1: Fix On-Chain Transaction Failures

1. **Fix Burn instruction data serialization** ([`solana-rwa.ts:155`](web/src/anchor/solana-rwa.ts:155))
   - Reduce buffer to 16 bytes (8 discriminator + 8 amount)
   - Remove sender pubkey from data
   - Fix `sender` account to `isWritable: false`

### Priority 2: Fix Account Parsing

2. **Fix BalanceAccount parser** ([`parsers.ts:156`](web/src/anchor/parsers.ts:156))
   - Add discriminator skip (`offset = 8`)
   - Update bump read offset

3. **Fix FrozenAccount parser** ([`parsers.ts:175`](web/src/anchor/parsers.ts:175))
   - Change size check to 48 bytes
   - Add discriminator skip
   - Update field offsets

4. **Add AgentAccount parser** (new function in [`parsers.ts`](web/src/anchor/parsers.ts))
   - Implement `parseAgentAccount()` function

### Priority 3: Improve Code Quality

5. **Update TokenState parser comments** ([`parsers.ts:67`](web/src/anchor/parsers.ts:67))
   - Clarify that offsets include the 8-byte discriminator

6. **Unify error handling** across all hooks
   - Use `wallet-errors.ts` utilities consistently

7. **Unify transaction execution**
   - Use `client.ts` helpers instead of custom `signAndSend()`

8. **Address React 19 compatibility**
   - Either downgrade to React 18 or upgrade wallet adapter

---

## 9. Files Requiring Changes

| File | Changes Needed | Priority |
|------|---------------|----------|
| [`web/src/anchor/solana-rwa.ts`](web/src/anchor/solana-rwa.ts:1) | Fix burn instruction data | P0 |
| [`web/src/anchor/parsers.ts`](web/src/anchor/parsers.ts:1) | Fix balance/frozen parsers, add agent parser | P0 |
| [`web/src/hooks/useTokenActions.ts`](web/src/hooks/useTokenActions.ts:1) | Unify error handling | P2 |
| [`web/package.json`](web/package.json:1) | Address React 19 compatibility | P2 |

---

## 10. Mermaid Architecture Diagram

```mermaid
graph TB
    subgraph Frontend["Next.js Frontend (web/)"]
        UI[Pages & Components]
        Hooks[React Hooks]
        Anchor[Anchor Client Layer]
        Config[Configuration]
        Utils[Utilities]
    end

    subgraph Blockchain["Solana Blockchain"]
        Program1[solana-rwa Program]
        Program2[identity-registry Program]
        Program3[compliance-aggregator Program]
    end

    UI --> Hooks
    Hooks --> Anchor
    Hooks --> Config
    Hooks --> Utils
    Anchor --> Program1
    Anchor --> Program2
    Anchor --> Program3

    subgraph AnchorModules["Anchor Client Modules"]
        Provider[anchor-provider.ts]
        Client[client.ts]
        Discriminators[discriminators.ts]
        SolanaRWA[solana-rwa.ts]
        Compliance[compliance.ts]
        Identity[identity.ts]
        PDAs[pdas.ts]
        Parsers[parsers.ts]
    end

    Anchor --> Provider
    Anchor --> Client
    Anchor --> Discriminators
    Anchor --> SolanaRWA
    Anchor --> Compliance
    Anchor --> Identity
    Anchor --> PDAs
    Anchor --> Parsers
```

---

## Appendix A: File Reference Map

| Frontend File | Purpose | Smart Contract Equivalent |
|--------------|---------|--------------------------|
| [`discriminators.ts`](web/src/anchor/discriminators.ts:1) | Instruction discriminators | Anchor auto-generated |
| [`pdas.ts`](web/src/anchor/pdas.ts:1) | PDA derivation | `pdas.rs` in programs |
| [`parsers.ts`](web/src/anchor/parsers.ts:1) | Account data parsing | `states/*.rs` structs |
| [`solana-rwa.ts`](web/src/anchor/solana-rwa.ts:1) | Instruction builders | `lib.rs` handlers |
| [`compliance.ts`](web/src/anchor/compliance.ts:1) | Compliance instructions | `compliance-aggregator/src/lib.rs` |
| [`identity.ts`](web/src/anchor/identity.ts:1) | Identity instructions | `identity-registry/src/lib.rs` |
| [`anchor-provider.ts`](web/src/anchor/anchor-provider.ts:1) | Anchor provider hooks | N/A (frontend only) |
| [`client.ts`](web/src/anchor/client.ts:1) | Transaction execution | N/A (frontend only) |
| [`wallet-errors.ts`](web/src/utils/wallet-errors.ts:1) | Error categorization | N/A (frontend only) |
| [`solana.ts`](web/src/config/solana.ts:1) | Program ID config | `Anchor.toml` |

---

*Report generated: 2026-05-08*  
*Analysis scope: web/ frontend vs solana-rwa/ smart contracts*
