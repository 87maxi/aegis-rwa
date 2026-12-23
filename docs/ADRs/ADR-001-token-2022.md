# ADR-001: Complete Migration to Token-2022

**Status:** Accepted  
**Date:** 2026-12-23  
**Authors:** Maximiliano  
**PR:** TBD

---

## Context

The current project uses a custom `solana-rwa` program that duplicates functionality native to SPL Token-2022. This duplication creates:

### Identified Problems

1. **Accumulated technical debt:** Maintaining a program that duplicates native functionality is unsustainable long-term
2. **Extensibility limitations:** Token-2022 extensions incompatible with custom programs
3. **Maintenance complexity:** Two systems (custom + native) increase testing surface
4. **Future incompatibility:** Solana ecosystem migrating toward Token-2022 as standard

### Current Architecture

```
┌─────────────────────────────────────┐
│  solana-rwa (Custom Program)        │
├─────────────────────────────────────┤
│  ❌ Mint/Transfer/Freeze            │
│  ❌ Balance management              │
│  ❌ Agent-based authorization       │
│  ❌ Freeze authority                 │
│                                     │
│  ⚠️ Duplicates Token-2022 functionality
└─────────────────────────────────────┘
```

### Token-2022 Requirements

For institutional RWA system we need:

1. **PermanentDelegate:** For clawback/regulatory compliance
2. **TransferHook:** To integrate compliance rules in transfer flow
3. **MintCloseAuthority:** For managing unused mint instances
4. **Metadata extension:** For NFT-style tokens with RWA information

---

## Decisions

### Primary Decision: Breakforward Migration

**Chosen option:** Complete replacement of custom program by Token-2022 SPL

```
┌─────────────────────────────────────┐
│  SPL Token-2022 (Native Program)    │
├─────────────────────────────────────┤
│  ✅ Mint/Transfer/Freeze (native)   │
│  ✅ PermanentDelegate               │
│  ✅ TransferHook (compliance-hook)  │
│  ✅ MintCloseAuthority              │
│  ✅ Metadata (optional)             │
│                                     │
│  ✅ Total ecosystem compatibility   │
└─────────────────────────────────────┘
```

### Enabled Token-2022 Extensions

```rust
// Token-2022 Configuration
TokenMetadataConfig {
  mint: Mint,
  name: "RWA Token",
  symbol: "RWA",
  uri: "https://metadata.rwa.example",
}

Token2022Config {
  extensions: vec![
    ExtensionType::PermanentDelegate,
    ExtensionType::TransferHook,
    ExtensionType::MintCloseAuthority,
    ExtensionType::Metadata,
  ],
  extensions_config: ExtensionsConfig {
    permanent_delegate: Some(clawback_authority),
    transfer_hook: Some(TransferHookConfig {
      initialize_handler: compliance_hook_program_id,
      transfer_hook_program_id: compliance_hook_program_id,
    }),
    mint_close_authority: None, // Optional
  }
}
```

### Configured Authorities

| Authority | Function | Program |
|-----------|----------|---------|
| `mint_authority` | Can mint new tokens | Admin wallet |
| `freeze_authority` | Can freeze accounts | Compliance team |
| `permanent_delegate` | Can force transfers (clawback) | Regulatory compliance |
| `transfer_hook` | Validation program | compliance-hook |

---

## Alternatives Considered

### Option 1: Dual Maintenance

Maintain `solana-rwa` and develop `Token-2022` in parallel.

**Pros:**
- No breaking changes for frontend
- Gradual migration without time pressure
- Incremental testing

**Cons:**
- Technical debt accumulates
- Duplicate testing (2 programs)
- Difficulty maintaining consistency
- Not sustainable long-term

**Conclusion:** ❌ Rejected - Unacceptable technical debt

### Option 2: Incremental Migration

Maintain both implementations for 3-6 months.

**Pros:**
- Smooth transition for users
- Time for debugging edge cases
- Rollback if issues arise

**Cons:**
- Operational complexity (2 active programs)
- Double testing for X months
- Increases temporary technical debt
- Larger attack surface

**Conclusion:** ❌ Rejected - Unacceptable operational complexity

### Option 3: Breakforward (Chosen)

Complete replacement: `solana-rwa` → Token-2022

**Pros:**
- Complete architectural cleanup
- Solid foundation for future extensions
- Technical debt reduction
- Total ecosystem compatibility

**Cons:**
- Breaking changes for frontend
- Existing scripts migration
- Complete testing required before deploy

**Conclusion:** ✅ Accepted - Benefits outweigh costs

---

## Consequences

### Benefits

1. **Technical debt reduction:**
   - Elimination of ~1500 lines of duplicate code
   - Single system to maintain
   - Smaller bug surface

2. **Native extension support:**
   - PermanentDelegate for regulatory clawback
   - TransferHook for automated compliance
   - Future extensions compatible by default

3. **Ecosystem compatibility:**
   - Existing wallets support Token-2022
   - Ecosystem tools compatible
   - Official SDKs (`@solana/spl-token`)

4. **Better developer experience:**
   - Less configuration
   - Simpler testing
   - More direct debugging

### Costs

1. **Breaking changes for frontend:**
   - `web/src/anchor/solana-rwa.ts` → `web/src/anchor/token-2022.ts`
   - `useTokenActions.ts` updated with `@solana/spl-token`
   - Deployment scripts updated

2. **Scripts migration:**
   - `scripts/create-token.ts` → `scripts/create-token-2022.ts`
   - `scripts/deploy.sh` → `runbooks/deploy/*.tx`

3. **Testing required:**
   - 20+ Bankrun tests to cover functionality
   - E2E tests to validate complete integration

### Risks and Mitigations

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Migration bugs | Medium | High | Extensive Bankrun testing |
| Frontend incompatibility | High | Medium | Automated migration scripts |
| Production break | Low | Critical | Deploy devnet first |
| Wallets don't support | Low | High | Mainstream wallets already support Token-2022 |

---

## Implementation Plan

### Phase 1: Preparation (Week 1)
- [ ] Create `scripts/create-token-2022.ts`
- [ ] Configure `@solana/spl-token` and `@solana/spl-token-2022`
- [ ] Document API differences between custom and Token-2022

### Phase 2: Implementation (Weeks 2-3)
- [ ] Implement `createMint` with extensions
- [ ] Configure PermanentDelegate
- [ ] Configure TransferHook
- [ ] Migrate frontend to use `@solana/spl-token`

### Phase 3: Testing (Week 3)
- [ ] 20+ Bankrun tests
- [ ] E2E Playwright tests
- [ ] Validate clawback functional
- [ ] Validate TransferHook functional

### Phase 4: Deploy (Week 4)
- [ ] Deploy to devnet
- [ ] Post-deploy smoke tests
- [ ] Update documentation
- [ ] Remove custom `solana-rwa` program

---

## API Mapping

### Solana-RWA Custom → Token-2022

| Custom Instruction | Token-2022 | Notes |
|-------------------|------------|-------|
| `initialize()` | `createMint()` | Native mint with extensions |
| `mint(to, amount)` | `mintTo()` | SPL token mint |
| `burn(from, amount)` | `burn()` | SPL token burn |
| `transfer(from, to, amount)` | `transfer()` | SPL token transfer |
| `freeze_account(account)` | `freezeAccount()` | Freeze with authority |
| `unfreeze_account(account)` | `thawAccount()` | Unfreeze with authority |
| `add_agent(agent)` | - | N/A (see P1-6) |
| `remove_agent()` | - | N/A (see P1-6) |

### Custom Authorities → Token-2022

| Custom Authority | Token-2022 | Correspondence |
|-----------------|------------|----------------|
| `owner` | `mint_authority` | Token minting |
| `freeze_authority` | `freeze_authority` | Freeze accounts |
| - | `permanent_delegate` | Clawback/regulatory |
| - | `transfer_hook` | Transfer validation |

---

## Testing Strategy

### Unit Tests (Mollusk)
- [ ] createMint with all extensions
- [ ] mintTo with authority validated
- [ ] transfer with TransferHook
- [ ] clawback with permanent_delegate
- [ ] freeze/thaw with freeze_authority

### Integration Tests (Bankrun)
- [ ] Complete flow: create token → mint → transfer
- [ ] TransferHook validates and allows transfer
- [ ] PermanentDelegate performs clawback
- [ ] Freeze authority freezes/unfreezes

### E2E Tests (Playwright)
- [ ] Create Token-2022 token in UI
- [ ] Mint tokens with UI
- [ ] Transfer tokens with UI
- [ ] Clawback with UI (authorized)

---

## Rollback Plan

### Rollback Procedure

1. **Stop deploy:** Cancel in-progress deploy
2. **Revert commits:** `git revert HEAD~N..HEAD`
3. **Re-deploy previous version:** Deploy of `solana-rwa` custom
4. **Notify stakeholders:** Communicate rollback
5. **Investigate root cause:** Post-mortem analysis

### Safety Checkpoints

- [ ] All tests pass locally
- [ ] Devnet deploy successful with smoke tests
- [ ] Frontend updated and validated
- [ ] Documentation updated
- [ ] Rollback procedures tested

---

## References

- [SPL Token-2022 Repository](https://github.com/solana-labs/token-program/tree/main/token-2022)
- [Token Extensions Documentation](https://spl.solana.com/token-2022)
- [@solana/spl-token Package](https://www.npmjs.com/package/@solana/spl-token)
- [Token-2022 JavaScript SDK](https://github.com/solana-labs/token-js)

---

## Appendix: Token-2022 Extensions Reference

### PermanentDelegate
Allows delegate to force transfers (clawback) for regulatory compliance.

```rust
// Create mint with permanent_delegate
createMint({
  mintAuthority: mint_authority,
  freezeAuthority: freeze_authority,
  extensions: {
    permanentDelegate: Some(clawback_authority)
  }
});

// Clawback operation
forceTransfer({
  from: wallet1,
  to: custodian,
  amount: 1000,
  account: clawback_authority,
});
```

### TransferHook
Allows validation logic execution before each transfer.

```rust
// Create mint with transfer_hook
createMint({
  extensions: {
    transferHook: {
      programId: compliance_hook_program_id
    }
  }
});

// Transfer with hook (automatic)
transfer({
  from: wallet1,
  to: wallet2,
  amount: 1000,
  programId: TOKEN_2022_PROGRAM_ID,
});
// → compliance_hook on_transfer() invoked automatically
```

### MintCloseAuthority
Allows closing mint after no longer needed for minting.

```rust
// Configure mint_close_authority
createMint({
  extensions: {
    mintCloseAuthority: Some(close_authority)
  }
});

// Close mint
closeMint({
  mint: token_mint,
  authority: close_authority,
});
```

---

**Generated:** 2026-12-23  
**Last Updated:** 2026-12-23
