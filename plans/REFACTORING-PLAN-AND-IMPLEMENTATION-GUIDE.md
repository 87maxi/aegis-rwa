# 📋 RWA Protocol - Refactoring Plan & Implementation Guide

**Date:** 21 December 2026  
**Version:** 1.0  
**Status:** Plan - Pending Implementation

---

## 🎯 Executive Summary

Based on comprehensive analysis of the build errors, warnings, and code structure, this document provides a detailed refactoring plan and implementation guide for the RWA Protocol Solana system.

### Current State Assessment

| Component | Status | Critical Issues | Warnings |
|-----------|--------|-----------------|----------|
| **pyth-mock** | 🔴 FAIL | 1 | 15+ |
| **reserve-oracle** | 🔴 FAIL | 2 | 15+ |
| **compliance-oracle** | 🔴 FAIL | 1 | 15+ |
| **compliance-hook** | 🔴 FAIL | 1 | 20+ |
| **identity-registry** | ✅ BUILDS | 0 | 0 |
| **compliance-aggregator** | ✅ BUILDS | 0 | 0 |

**Build Success Rate:** 2/8 programs (25%)

---

## 🔴 Critical Issues Identified

### 1. Anchor Feature Flag Mismatches

**Problem:** `#[program]` macro expects `custom-heap`, `custom-panic`, `anchor-debug`, `no-idl`, `no-log-ix-name` features but `anchor-lang` 0.30.x doesn't support these.

**Affected Programs:**
- pyth-mock (10 warnings)
- reserve-oracle (6 warnings)
- compliance-oracle (6 warnings)
- compliance-hook (6 warnings)

**Root Cause:** Anchor 0.30 removed several legacy features that older templates still reference.

### 2. Type Errors

| Error | Location | Description |
|-------|----------|-------------|
| `cannot move out of ctx.accounts.oracle` | compliance-oracle:99 | Trying to move immutable reference |
| `struct takes 4 lifetime arguments but 1 supplied` | compliance-hook:201 | CpiContext lifetime specification wrong |
| `type u64 cannot be dereferenced` | compliance-oracle:108 | Trying to dereference u64 field |

### 3. Unused Code & Imports

| Issue | Location | Impact |
|-------|----------|--------|
| `unused import: anchor_lang::prelude::*` | pyth-mock:248 | Clean code violation |
| `TransferHookInstruction` struct | compliance-hook:345 | Not used anywhere |
| Module re-exports pointing to `super::lib` | compliance-hook modules | Broken imports |

---

## 📁 Architecture & Directory Structure Audit

### Current Structure

```
solana-rwa/
├── programs/
│   ├── compliance-aggregator/  ✅ Existing
│   ├── compliance-hook/        ⚠️ Issues
│   ├── compliance-oracle/      ⚠️ Issues
│   ├── identity-registry/      ✅ Existing
│   ├── pyth-mock/              ⚠️ Issues
│   ├── reserve-oracle/         ⚠️ Issues
│   └── solana-rwa/             ⚠️ Main program
├── tests/                      ✅ Bankrun tests exist
├── runbooks/                   ✅ txtx runbooks
└── scripts/                    ✅ Auto-deploy scripts
```

### Recommended Structure (Standard Anchor)

```
solana-rwa/
├── programs/
│   ├── anchor-cli/             (Generated during build)
│   ├── idl/                    (IDL files)
│   ├── pyth-mock/src/
│   │   ├── lib.rs              (Main program logic)
│   │   ├── states.rs           (Account structs)
│   │   ├── errors.rs           (Error codes)
│   │   └── instructions/       (Instruction handlers)
│   │       ├── initialize.rs
│   │       ├── update.rs
│   │       └── get.rs
│   └── [other programs]/
├── client/                     (TypeScript/Python SDK)
├── tests/
│   ├── pyth-mock/
│   ├── reserve-oracle/
│   └── integration/
└── scripts/
    ├── build.sh
    ├── deploy.sh
    └── validate.sh
```

---

## 🎨 Phased Refactoring Plan

### Phase 0: Foundation Setup (Priority: CRITICAL)

**Objective:** Fix build infrastructure to enable compilation

**Tasks:**

#### 0.1: Update Anchor Dependencies
```toml
# Cargo.toml in each program
[dependencies]
anchor-lang = { version = "0.30.1" }  # Remove custom features
solana-program = "1.18.18"
spl-token-2022 = "1.0.0"
```

**Acceptance Criteria:**
- [ ] No `custom-heap`, `custom-panic` features in Cargo.toml
- [ ] No `test-bpf` feature (not available in 0.30.x)
- [ ] All programs can at least parse Cargo.toml

#### 0.2: Remove Dead Module Imports
```bash
# Remove broken module re-exports
rm programs/compliance-hook/src/events/mod.rs
rm programs/compliance-hook/src/instructions/mod.rs
rm programs/compliance-hook/src/states/mod.rs  
rm programs/compliance-hook/src/modules/mod.rs
rm programs/compliance-hook/src/pdas/mod.rs
```

**Acceptance Criteria:**
- [ ] No `super::lib` imports remain
- [ ] All types imported directly from `crate::`

#### 0.3: Fix CpiContext Lifetime
```rust
// Wrong:
pub fn transfer_hook<'a>(
    ctx: CpiContext<'a, TransferHook<'a>>,
    ...
)

// Correct:
pub fn transfer_hook<'a>(
    ctx: CpiContext<'a, TransferHook>,
    ...
)
```

**Acceptance Criteria:**
- [ ] `cargo build-sbf` passes for compliance-hook (struct errors)

### Phase 1: Fix Type Errors (Priority: HIGH)

**Objective:** Resolve all compilation errors

**Tasks:**

#### 1.1: Fix Immutable References
```rust
// Wrong:
let oracle = ctx.accounts.oracle;  // Tries to move

// Correct:
let oracle = &ctx.accounts.oracle;  // Borrows
```

**Files to Fix:**
- compliance-oracle:99 (get_compliance_status)

**Acceptance Criteria:**
- [ ] `cannot move out of` errors resolved
- [ ] All account accesses use proper borrowing

#### 1.2: Fix Numeric Operations
```rust
// Wrong:
version: *oracle.ofac_list_version  // Cannot deref u64

// Correct:
version: oracle.ofac_list_version
```

**Files to Fix:**
- compliance-oracle:108

**Acceptance Criteria:**
- [ ] `cannot be dereferenced` errors resolved

#### 1.3: Fix Type Conversions
```rust
// Wrong:
let is_stale = staleness > oracle.max_staleness;  // i64 vs u64

// Correct:
let is_stale = staleness > (oracle.max_staleness as i64);
```

**Files to Fix:**
- compliance-oracle:103

**Acceptance Criteria:**
- [ ] `mismatched types` for i64/u64 resolved

### Phase 2: Clean Up Warnings (Priority: MEDIUM)

**Objective:** Remove all compiler warnings

**Tasks:**

#### 2.1: Remove Unused Imports
```rust
// pyth-mock/src/lib.rs:248
// Remove this line if not used
use anchor_lang::prelude::*;
```

**Acceptance Criteria:**
- [ ] No `unused_imports` warnings
- [ ] No `unused_variable` warnings

#### 2.2: Remove Dead Code
```rust
// compliance-hook/src/lib.rs:345
pub struct TransferHookInstruction {}  // Not used

// Remove or implement if needed
```

**Acceptance Criteria:**
- [ ] No `dead_code` warnings

#### 2.3: Fix Account Structure
```rust
// InitializeFeed - fix init/payer order
#[derive(Accounts)]
pub struct InitializeFeed<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,  // mut must come BEFORE init

    #[account(
        init,
        payer = payer,
        seeds = [...],
        bump,
    )]
    pub feed: Account<'info, PriceFeed>,
}
```

**Acceptance Criteria:**
- [ ] No `init must be provided before payer` errors

### Phase 3: Code Organization (Priority: LOW)

**Objective:** Improve code structure and maintainability

**Tasks:**

#### 3.1: Split Large Files
```
lib.rs should be restructured:
- Module declarations at top
- Constants and types
- Program macro
- Functions organized by feature
```

**Acceptance Criteria:**
- [ ] Files under 500 lines preferred
- [ ] Clear section boundaries

#### 3.2: Standardize Naming
```
// Use snake_case for variables
let feed_id = ...  // Good
let feedID = ...   // Bad

// Use descriptive names
let is_stale_price = ...  // Good
let stale = ...           // Ambiguous
```

**Acceptance Criteria:**
- [ ] All identifiers follow Rust naming conventions
- [ ] Variables are self-documenting

#### 3.3: Add Comprehensive Comments
```rust
/// Initialize a new price feed
/// 
/// # Arguments
/// * `price` - Initial price value
/// * `confidence` - Confidence interval
/// * `expo` - Exponent for decimal places
/// 
/// # Returns
/// Result<()> - Ok(()) on success, Err(error) on failure
/// 
/// # Example
/// ```rust
/// let result = initialize_feed(
///     ctx, 
///     price: 100000000,  // $100 with 8 decimals
///     confidence: 1000,
///     expo: -6,
/// );
/// ```
```

**Acceptance Criteria:**
- [ ] All public functions have doc comments
- [ ] Complex logic has inline comments

---

## 📊 Implementation Methodology

### For Each Program (Repeat for all 4 programs)

#### Step 1: Analysis (30 min)
```bash
# 1. Read full source
cat programs/pyth-mock/src/lib.rs

# 2. Extract all errors
cargo build-sbf 2>&1 | grep "^error"

# 3. List all warnings  
cargo build-sbf 2>&1 | grep "warning"

# 4. Identify patterns
grep -n "pub fn\|pub struct\|pub enum" src/lib.rs
```

#### Step 2: Quick Fixes (1 hour)
1. Fix all error messages first
2. Fix all warnings second
3. Test build

#### Step 3: Refactoring (2 hours)
1. Remove dead code
2. Standardize naming
3. Add documentation

#### Step 4: Testing (1 hour)
1. Run bankrun tests
2. Verify logic
3. Update documentation

---

## ✅ Acceptance Criteria Checklist

### Build Success Criteria
- [ ] `cargo build-sbf` completes with 0 errors
- [ ] `.so` files generated in `target/deploy/`
- [ ] No warnings that indicate potential bugs

### Code Quality Criteria
- [ ] `clippy` passes with no warnings (`cargo clippy -- -W clippy::all`)
- [ ] All public functions have doc comments
- [ ] Code follows `rustfmt` formatting

### Test Coverage Criteria
- [ ] All functions have unit tests
- [ ] Bankrun tests pass for all programs
- [ ] Integration tests validate cross-program interactions

### Documentation Criteria
- [ ] README updated for each program
- [ ] ADRs created for major architectural decisions
- [ ] API documentation generated

---

## 📝 Implementation Timeline

| Phase | Duration | Dependencies | Owner |
|-------|----------|--------------|-------|
| Phase 0: Foundation | 2 hours | None | All |
| Phase 1: Type Fixes | 3 hours | Phase 0 | Core Team |
| Phase 2: Cleanup | 2 hours | Phase 1 | Core Team |
| Phase 3: Organization | 4 hours | Phase 2 | Core Team |
| Testing | 3 hours | All Phases | QA Team |
| **Total** | **14 hours** | - | - |

---

## 🚀 Next Steps

### Immediate (Today)
1. ✅ Create this refactoring plan (DONE)
2. ⏳ Implement Phase 0 fixes (2 hours)
3. ⏳ Validate build success

### Short-term (This Week)
1. ⏳ Implement Phase 1 type fixes (3 hours)
2. ⏳ Implement Phase 2 cleanup (2 hours)
3. ⏳ Run all tests

### Long-term (This Sprint)
1. ⏳ Implement Phase 3 organization (4 hours)
2. ⏳ Write comprehensive documentation
3. ⏳ Deploy to localnet
4. ⏳ UI integration testing

---

## 🎯 Success Metrics

| Metric | Current | Target |
|--------|---------|--------|
| Build Success Rate | 25% (2/8) | 100% (8/8) |
| Compiler Errors | 5 | 0 |
| Compiler Warnings | 50+ | 0 |
| Code Coverage | ~30% | 80%+ |
| Test Pass Rate | N/A | 100% |

---

**Generated:** 21 December 2026  
**Status:** Plan Ready for Implementation  
**Next Action:** Begin Phase 0 implementation
