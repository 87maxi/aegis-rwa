# Development Guide - AEGIS SOLANA

**Version:** 1.0  
**Last Updated:** 2026-12-25  
**Status:** ✅ Operational

---

## Development Environment Setup

### Prerequisites

```bash
# Install required tools
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sh -c "$(curl -sSfL https://release.solana.com/v1.18.18/install)"
cargo install --git https://github.com/coral-xyz/anchor avm --locked
nvm install 18
npm install -g yarn
```

### Verify Installation

```bash
rustc --version
solana --version
anchor --version
node --version
```

---

## Project Structure

```
kyc_aml_solana/
├── solana-rwa/                    # Smart Contracts
│   ├── programs/
│   │   ├── solana-rwa/           # Main token program
│   │   │   ├── src/
│   │   │   │   ├── lib.rs        # Main module
│   │   │   │   ├── states/       # Account definitions
│   │   │   │   ├── pdas/         # PDA derivations
│   │   │   │   ├── errors/       # ErrorCode
│   │   │   │   ├── events/       # Event definitions
│   │   │   │   └── tests/        # Unit tests
│   │   │   └── Cargo.toml
│   │   ├── identity-registry/    # KYC registry
│   │   ├── compliance-aggregator/ # Compliance engine
│   │   └── compliance-hook/      # Transfer hook
│   ├── tests/                     # Integration tests
│   ├── runbooks/                  # txtx deployment
│   ├── Anchor.toml
│   ├── Cargo.toml
│   └── txtx.yml
│
├── web/                           # Frontend
│   ├── src/
│   │   ├── app/                  # Next.js pages
│   │   ├── components/           # React components
│   │   ├── hooks/                # Custom hooks
│   │   ├── anchor/               # Anchor client
│   │   ├── providers/            # Context providers
│   │   └── wallet/               # Wallet system
│   └── package.json
│
└── docs/                          # Documentation
```

---

## Smart Contract Development

### Building Programs

```bash
cd solana-rwa

# Build all programs
cargo build --release

# Build specific program
cargo build --release --package solana_rwa

# Check compilation
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy -- -D warnings
```

### Testing

```bash
# Run all tests
cargo test --release

# Run specific test
cargo test --release test_transfer

# Run test with output
cargo test --release test_transfer -- --nocapture
```

### Writing Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::states::*;
    
    #[test]
    fn test_initialize_token() {
        // Setup test context
        let mut ctx = mock_context!();
        let token_id = [0u8; 16];
        
        // Execute instruction
        let result = initialize(
            ctx.accounts.clone(),
            "Test Token".to_string(),
            "TEST".to_string(),
            9,
            token_id,
        );
        
        // Assert results
        assert!(result.is_ok());
        let state = result.unwrap().token_state;
        assert_eq!(state.name, "Test Token");
        assert_eq!(state.decimals, 9);
    }
}
```

### Integration Tests (TypeScript)

```typescript
describe('Token Program Tests', () => {
  const program = anchor.Program.at(programId, provider);
  const [tokenState] = PublicKey.findProgramAddressSync(
    [Buffer.from("token"), owner.publicKey.toBuffer(), tokenId],
    program.programId
  );
  
  it('Initialize token', async () => {
    await program.methods
      .initialize("Test", "TST", 9, tokenId)
      .accounts({
        payer: owner.publicKey,
        tokenState,
        owner: owner.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([owner])
      .rpc();
    
    const state = await program.account.tokenState.fetch(tokenState);
    expect(state.name).toBe("Test");
  });
});
```

---

## Frontend Development

### Project Structure

```
web/src/
├── app/
│   ├── layout.tsx           # Root layout
│   ├── page.tsx             # Home page
│   ├── deploy/
│   │   └── page.tsx         # Deploy page
│   └── manage/
│       └── page.tsx         # Manage page
│
├── components/
│   ├── WalletConnect.tsx
│   ├── NetworkStatus.tsx
│   └── NotificationContainer.tsx
│
├── hooks/
│   ├── useTokenActions.ts
│   ├── useComplianceActions.ts
│   ├── useIdentityActions.ts
│   ├── useSolanaConnection.ts
│   └── useWalletManager.ts
│
└── anchor/
    ├── client.ts
    ├── pdas.ts
    ├── solana-rwa.ts
    ├── compliance.ts
    └── identity.ts
```

### Custom Hooks

**useTokenActions**
```typescript
import { useTransaction } from '@/anchor/client';
import { PublicKey } from '@solana/web3.js';

export function useTokenActions() {
  const transaction = useTransaction();
  
  const initialize = async (
    name: string,
    symbol: string,
    decimals: number,
    tokenId: string
  ) => {
    const tokenIdBytes = Buffer.from(tokenId).padEnd(16, '\0').slice(0, 16);
    const [tokenState] = PublicKey.findProgramAddressSync(
      [Buffer.from('token'), wallet.publicKey.toBuffer(), tokenIdBytes],
      program.programId
    );
    
    return transaction({
      instruction: program.methods
        .initialize(name, symbol, decimals, tokenIdBytes)
        .accounts({
          payer: wallet.publicKey,
          tokenState,
          owner: wallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .instruction(),
    });
  };
  
  return { initialize };
}
```

### Components

**WalletConnect Component**
```typescript
import { WalletMultiButton } from '@solana/wallet-adapter-react-ui';
import { WalletAdapterNetwork } from '@solana/wallet-adapter-base';

export function WalletConnect() {
  const [network, setNetwork] = useState<WalletAdapterNetwork>(
    WalletAdapterNetwork.Devnet
  );
  
  return (
    <div className="wallet-connect">
      <WalletMultiButton />
      <NetworkStatus network={network} />
    </div>
  );
}
```

---

## Deployment Workflow

### Local Development

```bash
# Terminal 1: Start validator
solana-test-validator --reset

# Terminal 2: Deploy programs
cd solana-rwa
anchor deploy

# Terminal 3: Start frontend
cd web
npm run dev
```

### Production Deployment

```bash
# 1. Build programs
cargo build --release

# 2. Deploy to target network
anchor deploy --provider.cluster mainnet-beta

# 3. Update frontend environment
cd web
cp .env.production .env.local
npm run build
```

### txtx Deployment (IaC)

```bash
# Deploy all programs
txtx run deployment --environment mainnet-beta

# Initialize states
txtx run compliance-initialization --environment mainnet-beta
txtx run identity-initialization --environment mainnet-beta
txtx run token-initialization --environment mainnet-beta
```

---

## Code Conventions

### Rust Style

```rust
// Module organization
pub mod states;
pub mod pdas;
pub mod errors;
pub mod events;

// Account structs
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, seeds = [...], bump)]
    pub account: Account<'info, MyAccount>,
    #[account(mut)]
    pub payer: Signer<'info>,
}

// Error handling
#[error_code]
pub enum ErrorCode {
    #[msg("Custom error message")]
    CustomError = 100,
}

// Events
#[event]
pub struct MyEvent {
    pub field1: Type1,
    pub field2: Type2,
}
```

### TypeScript Style

```typescript
// Type definitions
interface TokenState {
  owner: PublicKey;
  name: string;
  symbol: string;
  decimals: number;
}

// Hook pattern
export function useCustomHook() {
  const [state, setState] = useState<InitialState>(initialState);
  
  const action = useCallback(async () => {
    // Async operation
  }, [state]);
  
  return { state, action };
}

// Component pattern
export function MyComponent({ props }: Props) {
  const { action } = useCustomHook();
  
  return <button onClick={action}>Click</button>;
}
```

---

## Debugging

### Smart Contract Debugging

```bash
# Enable verbose logging
solana-test-validator --rpc-port 8899 --logging

# View program logs
solana logs

# Check account state
solana account <ACCOUNT_ADDRESS> --output json
```

### Frontend Debugging

```typescript
// Add logging
console.log('Transaction data:', {
  from: fromAddress,
  to: toAddress,
  amount: amount,
});

// Check wallet connection
console.log('Wallet:', {
  connected: wallet.connected,
  publicKey: wallet.publicKey?.toString(),
});
```

---

## Common Development Tasks

### Adding a New Program

1. Create new program directory
2. Add to `Cargo.toml` workspace
3. Update `Anchor.toml`
4. Write tests
5. Update `runbooks/` for deployment

### Adding a New Field

```rust
// 1. Add to state struct
#[account]
pub struct TokenState {
    pub existing_field: Type,
    pub new_field: NewType,
}

// 2. Update space calculation
#[account(
    init,
    space = 8 + std::mem::size_of::<TokenState>(),
)]

// 3. Update all instructions that modify the state
```

### Adding a New Error

```rust
#[error_code]
pub enum ErrorCode {
    #[msg("Existing error")]
    ExistingError = 100,
    
    #[msg("New error message")]
    NewError = 101,
}
```

---

## CI/CD Pipeline

### Automated Testing

```yaml
# .github/workflows/test.yml
name: Test
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - run: cargo test --release
      - run: yarn test
```

---

## Performance Optimization

### Account Optimization

```rust
// Use efficient data structures
pub struct TokenState {
    // Prefer fixed-size arrays over Vec for small counts
    pub agents: [Pubkey; 10],
    pub module_count: u16,
}

// Minimize account size
#[account]
pub struct CompactState {
    pub field1: u64,      // 8 bytes
    pub field2: u32,      // 4 bytes
}
```

### Transaction Optimization

```rust
// Bundle multiple operations
pub fn batch_transfer(
    ctx: Context<BatchTransfer>,
    transfers: Vec<Transfer>,
) -> Result<()> {
    for transfer in transfers {
        // Process all transfers in one transaction
    }
    Ok(())
}
```

---

## Security Checklist

- [ ] All accounts use PDA derivation
- [ ] All inputs validated (length, range)
- [ ] Authority checks before state changes
- [ ] No unchecked arithmetic
- [ ] Events emitted for state changes
- [ ] Comprehensive test coverage
- [ ] Error codes documented
- [ ] No hardcoded addresses
- [ ] Emergency controls implemented

---

## Resources

- [Anchor Documentation](https://docs.coral-xyz.com/)
- [Solana Documentation](https://docs.solana.com/)
- [SPL Token-2022](https://spl.solana.com/token-2022)
- [TypeScript Documentation](https://www.typescriptlang.org/docs/)

---

**For API reference, see [api/API_DOCS.md](../api/API_DOCS.md)**
