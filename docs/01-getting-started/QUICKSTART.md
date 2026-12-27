# 🚀 Getting Started

This section provides essential information for new contributors and users of AEGIS RWA.

## Quick Start Guide

### Prerequisites

#### 1. Rust Toolchain

```bash
# Install Rust with nightly toolchain for Solana
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default nightly
rustup component add rustfmt clippy
```

#### 2. Solana CLI

```bash
# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/v1.18.18/install)"

# Verify installation
solana-keygen --version
solana-program-test --version
```

#### 3. Anchor CLI

```bash
# Install Anchor version manager
cargo install --git https://github.com/coral-xyz/anchor avm --locked

# Install specific Anchor version
avm install 0.30.1
avm use 0.30.1

# Verify installation
anchor --version
```

#### 4. Node.js and npm

```bash
# Install Node.js 18+ using nvm
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
nvm install 18
nvm use 18

# Verify installation
node --version
npm --version
```

### Initial Setup

```bash
# Clone the repository
git clone https://github.com/codecrypto/rust-aegis-rwa.git
cd rust-aegis-rwa

# Set up Rust programs
cd solana-rwa
cargo build-bpf

# Set up frontend
cd ../web
npm install

# Start local validator
solana-test-validator --reset
```

### Running the Application

```bash
# Terminal 1: Start local validator
solana-test-validator --reset

# Terminal 2: Deploy programs
cd solana-rwa
anchor deploy

# Terminal 3: Start frontend
cd ../web
npm run dev
```

Access the application at **http://localhost:3000**

---

## System Requirements

### Minimum Requirements

| Component | Requirement |
|-----------|-------------|
| **CPU** | 4+ cores |
| **RAM** | 8GB+ |
| **Storage** | 50GB+ free space |
| **OS** | Linux (Ubuntu 20.04+), macOS 12+, or WSL2 on Windows |
| **Network** | Stable internet connection |

### Recommended Requirements

| Component | Recommendation |
|-----------|---------------|
| **CPU** | 8+ cores |
| **RAM** | 16GB+ |
| **Storage** | 100GB+ SSD |
| **Network** | 100Mbps+ connection |

---

## Directory Structure

```
aegis-rwa/
├── docs/                          # Consolidated documentation
├── solana-rwa/                    # Smart Contracts (Anchor)
│   ├── programs/                  # 8 Anchor programs
│   ├── tests/                     # Integration tests
│   ├── runbooks/                  # Deployment scripts
│   ├── Anchor.toml
│   └── Cargo.toml
├── legacy/                        # Deprecated programs
├── web/                           # Frontend (Next.js 14)
│   ├── src/
│   │   ├── app/                   # App Router pages
│   │   ├── components/            # React components
│   │   ├── hooks/                 # Custom hooks
│   │   └── anchor/                # Anchor clients
│   └── package.json
└── README.md
```

---

## Quick Reference

### Important Commands

```bash
# Build Rust programs
cargo build-bpf

# Run tests
cargo test --release

# Deploy to localnet
anchor deploy

# Start frontend
cd web && npm run dev

# Validate program IDs
./scripts/validate-program-ids.sh
```

### Useful Links

- [Architecture Documentation](../02-architecture/ARCHITECTURE.md)
- [API Reference](../03-api/API_DOCS.md)
- [Development Guide](../04-development/DEVELOPMENT.md)
- [Security Guide](../06-security/SECURITY.md)

---

## Next Steps

1. **Read the Architecture Guide** - Understand the system design
2. **Set up Development Environment** - Configure your local environment
3. **Run Tests** - Verify your setup
4. **Explore the Code** - Start contributing

---

**Version:** 2.1.0  |  **Last Updated:** 2026-12-27
