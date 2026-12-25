# AEGIS SOLANA - Documentation Index

**Version:** 3.0  
**Last Updated:** 2026-12-25  
**Status:** ✅ Production Ready

---

## Quick Navigation

| Category | Documentation |
|----------|---------------|
| 📚 **Architecture** | [System Architecture](architecture/ARCHITECTURE.md) |
| 🚀 **Deployment** | [Deployment Guide](deployment/DEPLOYMENT.md) |
| 🔧 **API Reference** | [API Documentation](api/API_DOCS.md) |
| 👨‍💻 **Development** | [Development Guide](development/DEVELOPMENT.md) |
| 🔒 **Security** | [Security Architecture](security/SECURITY.md) |
| 📋 **Program IDs** | [Program ID Reference](reference/PROGRAM_IDS.md) |
| 📝 **ADRs** | [Architecture Decision Records](architecture/#adrs) |

---

## Documentation Overview

### Core Documentation

#### [System Architecture](architecture/ARCHITECTURE.md)
Complete system architecture documentation including:
- 8-solution design overview
- Smart contract descriptions and data models
- Frontend architecture and components
- Security architecture
- Development workflows
- Error handling

#### [Deployment Guide](deployment/DEPLOYMENT.md)
Comprehensive deployment instructions for:
- Localnet deployment (Anchor CLI)
- Surfpool/txtx Infrastructure-as-Code deployment
- Environment configuration
- Verification procedures
- Troubleshooting

#### [API Documentation](api/API_DOCS.md)
Full API reference for all 8 programs:
- `solana-rwa` - Core tokenization
- `identity-registry` - KYC registry
- `compliance-aggregator` - Compliance engine
- `compliance-hook` - Transfer hook
- `credential-issuer` - KYC/AML credentials
- `compliance-oracle` - OFAC/sanctions
- `pyth-mock` - Price feed
- `reserve-oracle` - Proof of reserves

#### [Development Guide](development/DEVELOPMENT.md)
Developer workflow documentation:
- Environment setup
- Building and testing
- Code conventions
- Debugging techniques
- CI/CD pipeline

#### [Security Architecture](security/SECURITY.md)
Security documentation covering:
- PDA derivation security
- Access control matrix
- Error handling
- Security testing
- Audit summary

#### [Program IDs](reference/PROGRAM_IDS.md)
Program ID reference across environments:
- Localnet (Surfpool)
- Devnet
- Mainnet-beta

---

### Architecture Decision Records (ADRs)

ADRs document key architectural decisions and their rationale.

| ADR | Title | Status |
|-----|-------|--------|
| [ADR-001](architecture/ADR-001-token-2022.md) | Token-2022 Integration | Accepted |
| [ADR-002](architecture/ADR-002-oracles.md) | Oracle Architecture | Accepted |
| [ADR-003](architecture/ADR-003-testing.md) | Testing Strategy | Accepted |
| [ADR-004](architecture/ADR-004-automation.md) | Automation with Txtx | Accepted |
| [ADR-005](architecture/ADR-005-security.md) | Security & Mainnet | Accepted |

---

## Directory Structure

```
docs/
├── INDEX.md                       # This file
├── architecture/
│   ├── ARCHITECTURE.md           # Main architecture docs
│   └── ADR-00{1-5}*.md           # Architecture Decision Records
├── deployment/
│   ├── DEPLOYMENT.md             # Deployment guide
│   └── TXTX_REFERENCE.md         # txtx syntax reference
├── api/
│   └── API_DOCS.md               # API reference
├── development/
│   └── DEVELOPMENT.md            # Dev guide
├── security/
│   └── SECURITY.md               # Security docs
├── audits/
│   └── AUDIT_REPORT.md           # Audit findings
└── reference/
    └── PROGRAM_IDS.md            # Program ID reference
```

---

## Maintenance

### Adding New Documentation

1. Create file in appropriate category
2. Update this index with new entry
3. Add to quick navigation table

### Updating Existing Documentation

1. Update document with new information
2. Update "Last Updated" date
3. Add version number if significant changes

---

**All documentation is in English for consistency and clarity.**
