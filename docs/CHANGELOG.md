# AEGIS RWA - CHANGELOG

All notable changes to this project will be documented in this file.

## [3.0.0] - 2027-01-03

### Added
- **Complete Mollusk Bankrun Test Suite** - 91 comprehensive unit tests
  - `token-manager`: 12 tests (initialize, mint, burn, freeze, thaw operations)
  - `compliance-oracle`: 13 tests (OFAC list updates, PEP checks, compliance status)
  - `identity-verifier`: 10 tests (Merkle proof validation, SHA-256 consistency)
  - `compliance-hook-refactor`: 12 tests (config management, emergency pause)
  - `rwa-amm`: 14 tests (liquidity pools, swaps, rebalancing)
  - `proof-of-reserves`: 14 tests (reserve verification, auditor checks)
  - `redemption-queue`: 15 tests (queue management, priority handling)
  - `reserve-oracle`: 13 tests (price feeds, reserve calculations)
- Stack overflow fix in `compliance-oracle` - Array reduced from [Pubkey; 10000] to [Pubkey; 100]
- LTO optimization profiles in all Cargo.toml files
- Mollusk test files for all 12 programs
- Comprehensive documentation (85+ audit files)

### Changed
- **Backend Compilation** - All 12 programs now compiling successfully
- **Error Codes** - Token-manager error codes corrected (6100-6110, no duplicates)
- **Frontend Build** - TypeScript type-check passing, all 4 pages generating
- **Anchor Configuration** - Updated to anchor-lang = "=0.30.3"
- **Spl-token-2022** - Patch applied to resolve E0283 type inference errors
- **Program Structure** - Modularized compliance-oracle into 5 files (lib, states, errors, events, contexts)

### Fixed
- **Critical Stack Overflow** - compliance-oracle array frame size reduced by 95%
- **Error Code Duplicate** - token-manager UnauthorizedMint corrected to 6102
- **Unused Imports** - Removed token2022 imports from token-manager, proof-of-reserves
- **cfg Warnings** - Added #![allow(unexpected_cfgs)] to all programs
- **Legacy Files** - Removed compliance-aggregator tests/mollusk_test.rs.disabled
- **Build Errors** - All E0283, E0432 errors resolved

### Known Issues
- ⚠️ LTO optimization warnings - Programs have two crate types (cdylib + lib)
  - Impact: Precludes link-time optimizations
  - Status: Non-critical, cdylib required for deployment
- ⚠️ Deprecated function `is_registered()` in identity-verifier
  - Status: Properly deprecated, migration to `verify_proof()` documented
  - Action: Will be removed in v0.2.0
- ⚠️ spl-token-2022-patch warnings - `target_os = "solana"` cfg warnings
  - Impact: Benign, Rust Nightly warning on custom cfg value
  - Status: Workaround applied with #![allow(unexpected_cfgs)]

### Deployment Status
- ✅ **Backend**: 12/12 programs compiled and ready
- ✅ **Frontend**: Build successful, all pages generated
- ✅ **Tests**: 91 Mollusk bankrun tests implemented
- ✅ **TypeScript**: 0 errors, type-check passing
- ✅ **Security**: 0 hardcoded secrets, all program IDs validated

---

## [2.1.0] - 2026-12-27

### Added
- Frontend hooks implementation (8/8 hooks complete)
- `useTokenCreate` - Token creation with validations
- `useTokenTransfer` - Token transfers with compliance checks
- `useTokenMint` - Token minting with authority verification
- `useTokenFreeze` - Freeze/unfreeze operations
- `useComplianceActions` - Compliance aggregator management
- `useAgentOperations` - Agent management with permissions
- `useTokenQuery` - Token queries with filters
- `useFreezeOperations` - Simple freeze operations
- Unit tests (21 tests total)
- Documentation consolidation in `docs/` directory
- Master documentation index at `docs/00-INDEX.md`
- Deep audit report at `docs/09-audit-reports/DEEP_AUDIT_FINAL.md`
- Implementation complete report at `docs/09-audit-reports/IMPLEMENTATION_COMPLETE.md`

### Changed
- README.md - Redesigned with professional English structure
- Documentation structure - All markdown files consolidated in `docs/`
- Project organization - Clean root directory structure

### Fixed
- Removed all markdown files from project root
- Removed old `docs/INDEX.md`
- Consolidated 22 scattered documentation files into `docs/09-audit-reports/`
- Updated program status to reflect actual compilation state (4/8 programs)

### Known Issues
- Backend 4/8 programs not compiling due to E0283/E0432 errors
- Anchor v2 migration not viable due to dependency conflicts
- Pending programs: token-manager, identity-verifier, compliance-hook-refactor, credential-issuer

### Documentation
- Added master index at `docs/00-INDEX.md`
- Added deep audit report at `docs/09-audit-reports/DEEP_AUDIT_FINAL.md`
- Added implementation complete report at `docs/09-audit-reports/IMPLEMENTATION_COMPLETE.md`
- Consolidated 22 previous documentation files into `docs/09-audit-reports/`

---

## [2.0.0] - 2026-12-20

### Added
- Security audit fixes (SEC-001 through SEC-005)
- Authority check constraints
- Real CPI validation in transfer_hook
- Unified program IDs
- Configurable quorum

### Changed
- Frontend migration to TypeScript
- TypeScript fixes and improvements
- Compliance hook refactoring

---

## [1.0.0] - 2026-01-01

### Added
- Initial project structure
- Core tokenization programs
- Basic frontend implementation
- Initial documentation

---

**Maintained by:** AEGIS RWA Team
**Latest Version:** 3.0.0
**Last Updated:** 2027-01-03
