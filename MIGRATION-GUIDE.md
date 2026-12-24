# AEGIS SOLANA - Migration Guide

## Overview

This guide helps migrate from previous versions to the current AEGIS SOLANA implementation.

## Changes Summary

### Breaking Changes

#### Anchor Version
- **Previous:** Anchor 0.30.x (incompatible versions)
- **Current:** Anchor 0.30.1 (unified across all programs)
- **Action:** Update `anchor-lang` and `anchor-spl` to 0.30.1

#### Borsh Serialization
- **Previous:** `borsh = "1.4"` with incompatible derives
- **Current:** Removed problematic derives, using Anchor prelude traits
- **Action:** Update structs using `#[derive(BorshSerialize, BorshDeserialize)]`

#### realloc() Deprecation
- **Previous:** Using deprecated `realloc()` method
- **Current:** Using new `resize()` method
- **Action:** Replace all `realloc()` calls with `resize()`

### New Features

#### Compliance Hook
- Emergency pause functionality
- Transfer limits configuration
- Price feed validation
- Attestation validation

#### Credential Issuer
- Credential hash-based PDA derivation
- Status management (active/suspended/revoked)
- Multiple credential types (KYC/AML/Custom)

## Migration Steps

### Step 1: Update Workspace Dependencies

**Cargo.toml (workspace root):**
```toml
[workspace.dependencies]
anchor-lang = "0.30.1"
anchor-spl = "0.30.1"
solana-program = "1.18.18"
spl-token = "4.0.0"
spl-token-2022 = "1.0.0"
borsh = "1.4"  # Updated for compatibility
```

### Step 2: Update Individual Programs

**Each program's Cargo.toml:**
```toml
[dependencies]
anchor-lang = { workspace = true }
anchor-spl = { workspace = true }
solana-program = { workspace = true }
spl-token = { workspace = true }
spl-token-2022 = { workspace = true }
```

### Step 3: Fix Borsh Serialization

**Before:**
```rust
#[derive(BorshSerialize, BorshDeserialize)]
pub struct MyStruct {
    // fields
}
```

**After:**
```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MyStruct {
    // fields
}
// Borsh traits handled by Anchor prelude
```

### Step 4: Update realloc() → resize()

**Before:**
```rust
account.realloc(new_size, payer)?;
```

**After:**
```rust
account.resize(new_size)?;
```

### Step 5: Update PDA Derivation

**Before (credential-issuer):**
```rust
seeds = [b"credential", user_did.as_ref()]
```

**After:**
```rust
seeds = [b"credential", credential_hash.as_ref()]
```

### Step 6: Add Required Error Codes

**errorCode enum updates:**
```rust
#[error_code]
pub enum ErrorCode {
    #[msg("Credential ID does not match")]
    InvalidCredential = 200,
    #[msg("Credential type is invalid")]
    InvalidCredentialType = 202,
    // ... other codes
}
```

### Step 7: Update Contexts

**New context pattern:**
```rust
#[derive(Accounts)]
pub struct MyContext<'info> {
    #[account(
        seeds = [b"label", &hash],
        bump,
    )]
    pub account: Account<'info, MyAccount>,
}
```

### Step 8: Update Instructions

**New instruction pattern:**
```rust
pub fn new_instruction(
    ctx: Context<NewContext>,
    hash: [u8; 32],
) -> Result<()> {
    // implementation
}
```

## Compatibility Notes

### Solana Program Version
- Required: Solana 1.18.18+
- Compatible with Solana 1.17+ with minor adjustments

### Token-2022
- Full compatibility with Token-2022
- TransferHook integration working
- Metadata extension support

### Anchor CLI
- Required: Anchor CLI 0.30.1+
- Recommended: Latest stable version

## Testing

### Run Unit Tests
```bash
cargo test --release
```

### Deploy to Localnet
```bash
solana-test-validator
anchor deploy
```

### Integration Tests
```bash
cargo test --release -- --test-threads=1
```

## Known Issues

### Issue 1: Borsh 1.4 Compatibility
**Symptom:** `cannot find derive macro BorshSerialize`
**Solution:** Use `#[derive(Clone, Debug)]` instead, Anchor handles serialization

### Issue 2: Context Imports
**Symptom:** `unresolved import contexts`
**Solution:** Add `pub mod contexts;` and `pub use contexts::*;` in lib.rs

### Issue 3: PDA Seeds
**Symptom:** `expected &[u8], found &[AccountInfo]`
**Solution:** Use `hash.as_ref()` instead of `account.as_ref()` in seeds

### Issue 4: Clock::get() in Tests
**Symptom:** `UnsupportedSysvar`
**Solution:** Use fixed timestamp in test helpers

## Rollback Procedure

If migration fails, rollback to previous state:
```bash
git checkout <previous-commit>
cargo clean
cargo build --release
```

## Support

For migration assistance:
1. Review API documentation
2. Check unit tests for examples
3. Contact support team

## Version History

### v1.0.0 (Current)
- Anchor 0.30.1 unified
- Borsh 1.4 compatibility
- resize() instead of realloc()
- Comprehensive unit tests
- Full API documentation

### v0.9.0 (Previous)
- Mixed Anchor versions
- Borsh 1.4 issues
- Deprecated realloc()
- Limited test coverage

---

*Last Updated: 2026-01-XX*
