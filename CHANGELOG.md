# AEGIS RWA - CHANGELOG

All notable changes to this project will be documented in this file.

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
**Latest Version:** 2.1.0  
**Last Updated:** 2026-12-27
