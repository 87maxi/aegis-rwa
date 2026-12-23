# PHASE 1: TOKEN-2022 MIGRATION - IMPLEMENTATION PLAN

**Date:** 2026-12-23  
**Phase:** 1 - Token-2022 Migration  
**Timeline:** Weeks 2-3 (3 weeks)  
**Status:** 🚀 Starting Now

---

## 📋 Phase Objectives

1. **Replace custom `solana-rwa` program with Token-2022 native**
2. **Implement PermanentDelegate extension** for clawback/regulatory compliance
3. **Implement TransferHook extension** for compliance validation
4. **Implement MintCloseAuthority extension** for mint lifecycle management
5. **Update frontend** to use `@solana/spl-token` SDK
6. **Execute 20+ Bankrun tests** to validate functionality
7. **Run E2E Playwright tests** for UI integration

---

## 🎯 Phase 1 Tasks

### Task 1.1: Create Token-2022 Script

**File:** `solana-rwa/scripts/create-token-2022.ts`

**Purpose:** Create Token-2022 mint with all required extensions

**Features:**
- Create mint with `@solana/spl-token` v0.4.0+
- Configure PermanentDelegate authority
- Configure TransferHook program ID
- Configure MintCloseAuthority
- Optional: Metadata extension
- Return mint address and config

**Implementation:**
```typescript
import {
  createMint,
  getAccount,
  getAssociatedTokenAddress,
  mintTo,
  createInitializePermanentDelegateInstruction,
  createEnableCpiGuardInstruction,
  createInitializeTransferHookInstruction,
  createInitializeMintCloseAuthorityInstruction,
} from "@solana/spl-token";
import { Connection, Keypair, PublicKey } from "@solana/web3.js";

export interface CreateToken2022Params {
  name: string;
  symbol: string;
  decimals: number;
  totalSupply: bigint;
  mintAuthority: Keypair;
  freezeAuthority: Keypair;
  clawbackAuthority: Keypair; // PermanentDelegate
  transferHookProgramId: PublicKey;
  metadataUri?: string;
}

export interface CreateToken2022Result {
  mint: PublicKey;
  metadata?: PublicKey;
  token2022Config: {
    permanentDelegate: PublicKey;
    transferHookProgramId: PublicKey;
    mintCloseAuthority?: PublicKey;
  };
}

export async function createToken2022(
  connection: Connection,
  payer: Keypair,
  params: CreateToken2022Params
): Promise<CreateToken2022Result> {
  const {
    name,
    symbol,
    decimals,
    totalSupply,
    mintAuthority,
    freezeAuthority,
    clawbackAuthority,
    transferHookProgramId,
    metadataUri,
  } = params;

  // Create mint keypair
  const mint = Keypair.generate();

  // Create transaction
  const transaction = new Transaction();

  // Add instructions
  transaction.add(
    SystemProgram.createAccount({
      fromPubkey: payer.publicKey,
      newAccountPubkey: mint.publicKey,
      lamports: await connection.getMinimumBalanceForRentExemption(
        TOKEN_2022_MINT_SIZE
      ),
      space: TOKEN_2022_MINT_SIZE,
      programId: TOKEN_2022_PROGRAM_ID,
    }),

    // Initialize mint
    initializeMint({
      mint: mint.publicKey,
      decimals,
      mintAuthority: mintAuthority.publicKey,
      freezeAuthority: freezeAuthority.publicKey,
    }),

    // Initialize PermanentDelegate
    createInitializePermanentDelegateInstruction(
      mint.publicKey,
      clawbackAuthority.publicKey,
      mintAuthority.publicKey
    ),

    // Initialize TransferHook
    createInitializeTransferHookInstruction(
      mint.publicKey,
      transferHookProgramId,
      false // initializeAccount: false
    ),

    // Optional: MintCloseAuthority
    createInitializeMintCloseAuthorityInstruction(
      mint.publicKey,
      mintAuthority.publicKey,
      mintAuthority.publicKey
    ),
  );

  // Sign and send
  const signature = await sendAndConfirmTransaction(
    connection,
    transaction,
    [payer, mint],
    { skipPreflight: false }
  );

  console.log(`Token-2022 created: ${mint.publicKey.toBase58()}`);
  console.log(`Signature: ${signature}`);

  // Optional: Create metadata if provided
  let metadata: PublicKey | undefined;
  if (metadataUri) {
    metadata = await createMetadata(
      connection,
      payer,
      mint.publicKey,
      name,
      symbol,
      metadataUri,
      clawbackAuthority.publicKey
    );
  }

  return {
    mint: mint.publicKey,
    metadata,
    token2022Config: {
      permanentDelegate: clawbackAuthority.publicKey,
      transferHookProgramId,
      mintCloseAuthority: mintAuthority.publicKey,
    },
  };
}
```

**Acceptance Criteria:**
- [ ] Script compiles without errors
- [ ] Creates Token-2022 mint with all extensions
- [ ] PermanentDelegate configured correctly
- [ ] TransferHook configured correctly
- [ ] MintCloseAuthority configured correctly
- [ ] Metadata creation works if provided
- [ ] 5+ unit tests pass

---

### Task 1.2: Implement Compliance Hook TransferHook

**File:** `solana-rwa/programs/compliance-hook/src/lib.rs`

**Purpose:** Implement complete TransferHook callback for Token-2022

**Current State:**
- Program exists with basic instructions
- `transfer_hook` function is commented out
- Need to implement full validation logic

**Implementation:**
```rust
// compliance-hook/src/lib.rs

// Add modules for oracles
pub mod oracles;
pub mod credential_verification;

use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use anchor_spl::token_2022::{self, Token2022, Transfer};
use spl_token_2022::extension::StateWithExtensions;

#[program]
pub mod compliance_hook {
    use super::*;

    /// TransferHook callback - Called by Token-2022 before each transfer
    pub fn transfer_hook(
        ctx: CpiContext<'_, '_, '_, '_, TransferHook<'_>>,
        _transfer_hook_data: Vec<u8>,
    ) -> Result<()> {
        let config = &ctx.accounts.config;
        let sender = &ctx.accounts.sender;
        let receiver = &ctx.accounts.receiver;
        
        // 1. Verify pause status
        require!(!config.paused, ErrorCode::TransferPaused);
        
        // 2. Validate KYC if required
        if config.kyc_required {
            // CPI to credential-issuer to verify sender KYC
            let sender_kyc_verified = credential_verification::verify_identity(
                &ctx.remaining_accounts,
                sender.key(),
                CredentialType::KYC,
            )?;
            require!(sender_kyc_verified, ErrorCode::SenderNotVerified);
            
            // CPI to credential-issuer to verify receiver KYC
            let receiver_kyc_verified = credential_verification::verify_identity(
                &ctx.remaining_accounts,
                receiver.key(),
                CredentialType::KYC,
            )?;
            require!(receiver_kyc_verified, ErrorCode::ReceiverNotVerified);
        }
        
        // 3. Validate OFAC compliance
        if config.ofac_check {
            let sender_sanctioned = oracles::check_sanctions(
                &ctx.remaining_accounts,
                sender.key(),
            )?;
            require!(!sender_sanctioned, ErrorCode::SenderSanctioned);
            
            let receiver_sanctioned = oracles::check_sanctions(
                &ctx.remaining_accounts,
                receiver.key(),
            )?;
            require!(!receiver_sanctioned, ErrorCode::ReceiverSanctioned);
        }
        
        // 4. Validate transfer amount
        if let Some(max_amount) = config.max_transfer_amount {
            let transfer_amount = get_transfer_amount(&ctx.remaining_accounts)?;
            require!(transfer_amount <= max_amount, ErrorCode::TransferAmountExceeded);
        }
        
        // 5. Validate Pyth price if needed
        if config.needs_price_validation {
            oracles::validate_pyth_price(
                &ctx.remaining_accounts,
                config.price_feed_id,
                config.max_staleness,
                config.max_confidence,
            )?;
        }
        
        // 6. Validate PoR reserves
        if config.needs_reserve_check {
            oracles::validate_reserves(
                &ctx.remaining_accounts,
                config.reserve_attestation_pda,
            )?;
        }
        
        // 7. Emit validation event
        emit!(TransferValidated {
            sender: sender.key(),
            receiver: receiver.key(),
            timestamp: Clock::get()?.unix_timestamp,
        });
        
        Ok(())
    }
}

// Oracles validation module
pub mod oracles {
    use super::*;
    
    /// Check if address is sanctioned
    pub fn check_sanctions(
        remaining_accounts: &[AccountInfo],
        address: Pubkey,
    ) -> Result<bool> {
        // Find compliance-oracle account
        let oracle_account = remaining_accounts.iter()
            .find(|ai| ai.key() == &COMPLIANCE_ORACLE_ID)
            .ok_or(ErrorCode::OracleAccountNotFound)?;
        
        let oracle = ComplianceOracle::from_account_info(oracle_account)?;
        
        // Check if address in sanctioned list
        let is_sanctioned = oracle.sanctioned_addresses[..(oracle.sanctioned_count as usize)]
            .contains(&address);
        
        Ok(is_sanctioned)
    }
    
    /// Validate Pyth price feed
    pub fn validate_pyth_price(
        remaining_accounts: &[AccountInfo],
        feed_id: Pubkey,
        max_staleness: i64,
        max_confidence: u64,
    ) -> Result<()> {
        // Find Pyth price feed account
        let price_feed = remaining_accounts.iter()
            .find(|ai| ai.key() == &feed_id)
            .ok_or(ErrorCode::PriceFeedNotFound)?;
        
        // Parse price data
        let price_data = parse_price_data(price_feed)?;
        
        // Validate freshness
        let staleness = Clock::get()?.unix_timestamp - price_data.publish_time as i64;
        require!(staleness <= max_staleness, ErrorCode::StalePrice);
        
        // Validate confidence
        require!(
            price_data.confidence <= max_confidence,
            ErrorCode::LowPriceConfidence
        );
        
        Ok(())
    }
    
    /// Validate PoR reserves
    pub fn validate_reserves(
        remaining_accounts: &[AccountInfo],
        attestation_pda: Pubkey,
    ) -> Result<()> {
        // Find attestation account
        let attestation = remaining_accounts.iter()
            .find(|ai| ai.key() == &attestation_pda)
            .ok_or(ErrorCode::AttestationNotFound)?;
        
        let attestation_account = Attestation::from_account_info(attestation)?;
        
        // Validate quorum
        require!(attestation_account.quorum_reached, ErrorCode::NoQuorum);
        
        // Validate freshness
        let staleness = Clock::get()?.unix_timestamp - attestation_account.timestamp;
        require!(
            staleness <= (attestation_account.max_staleness as i64),
            ErrorCode::AttestationExpired
        );
        
        // Validate reserve backing
        require!(
            attestation_account.total_reserves >= attestation_account.total_supply,
            ErrorCode::InsufficientReserves
        );
        
        Ok(())
    }
}

// Credential verification module
pub mod credential_verification {
    use super::*;
    
    /// Verify identity credential
    pub fn verify_identity(
        remaining_accounts: &[AccountInfo],
        wallet: Pubkey,
        credential_type: CredentialType,
    ) -> Result<bool> {
        // Find credential-issuer account
        let credential_pda = derive_credential_pda(
            remaining_accounts,
            &WALLET_DID_MAP[&wallet],
        )?;
        
        let credential = Credential::from_account_info(&credential_pda)?;
        
        // Validate credential
        require!(
            credential.status == CredentialStatus::Active,
            ErrorCode::CredentialNotActive
        );
        
        require!(
            credential.credential_type == credential_type,
            ErrorCode::CredentialTypeMismatch
        );
        
        require!(
            !credential.is_expired(Clock::get()?.unix_timestamp),
            ErrorCode::CredentialExpired
        );
        
        Ok(true)
    }
}
```

**Acceptance Criteria:**
- [ ] transfer_hook function implemented and uncommented
- [ ] KYC validation CPI functional
- [ ] OFAC validation CPI functional
- [ ] PoR validation CPI functional
- [ ] Pyth price validation CPI functional
- [ ] Emergency pause blocks transfers
- [ ] 15+ Mollusk unit tests pass

---

### Task 1.3: Update Frontend for Token-2022

**Files to update:**
- `web/src/anchor/token-2022.ts` (new file)
- `web/src/hooks/useTokenActions.ts`
- `web/src/components/manage/forms/`

**New File: token-2022.ts**
```typescript
import {
  createMint,
  mintTo,
  transfer,
  freezeAccount,
  thawAccount,
  getAccount,
  getAssociatedTokenAddress,
  createInitializePermanentDelegateInstruction,
  createInitializeTransferHookInstruction,
  createInitializeMintCloseAuthorityInstruction,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Connection, Keypair, PublicKey, Transaction } from "@solana/web3.js";

export interface Token2022Config {
  mint: PublicKey;
  metadata?: PublicKey;
  permanentDelegate: PublicKey;
  transferHookProgramId: PublicKey;
  mintCloseAuthority: PublicKey;
}

export class Token2022Client {
  constructor(
    private connection: Connection,
    private payer: Keypair
  ) {}

  async createToken2022(params: {
    name: string;
    symbol: string;
    decimals: number;
    totalSupply: bigint;
    clawbackAuthority: Keypair;
    transferHookProgramId: PublicKey;
  }): Promise<Token2022Config> {
    const { mintAuthority, freezeAuthority } = this.getAuthorities();
    
    // Create mint with extensions
    const mint = await createMintWithExtensions(
      this.connection,
      this.payer,
      {
        decimals: params.decimals,
        mintAuthority: mintAuthority.publicKey,
        freezeAuthority: freezeAuthority.publicKey,
        extensions: {
          permanentDelegate: params.clawbackAuthority.publicKey,
          transferHook: {
            programId: params.transferHookProgramId,
          },
          mintCloseAuthority: mintAuthority.publicKey,
        },
      }
    );

    return {
      mint: mint.publicKey,
      permanentDelegate: params.clawbackAuthority.publicKey,
      transferHookProgramId: params.transferHookProgramId,
      mintCloseAuthority: mintAuthority.publicKey,
    };
  }

  async transferTokens(
    from: PublicKey,
    to: PublicKey,
    amount: bigint,
    token2022Config: Token2022Config
  ): Promise<string> {
    const fromToken = await getAssociatedTokenAddress(
      token2022Config.mint,
      from,
      true, // allowCPI
      TOKEN_2022_PROGRAM_ID
    );

    const toToken = await getAssociatedTokenAddress(
      token2022Config.mint,
      to,
      false,
      TOKEN_2022_PROGRAM_ID
    );

    const tx = await transfer({
      connection: this.connection,
      payer: this.payer,
      from: fromToken,
      to: toToken,
      owner: this.payer.publicKey,
      amount: Number(amount),
      programId: TOKEN_2022_PROGRAM_ID,
    });

    const signature = await this.connection.sendTransaction(tx);
    await this.connection.confirmTransaction(signature);

    return signature;
  }

  async clawback(
    from: PublicKey,
    to: PublicKey,
    amount: bigint,
    config: Token2022Config
  ): Promise<string> {
    const fromToken = await getAssociatedTokenAddress(
      config.mint,
      from,
      true,
      TOKEN_2022_PROGRAM_ID
    );

    const toToken = await getAssociatedTokenAddress(
      config.mint,
      to,
      true,
      TOKEN_2022_PROGRAM_ID
    );

    const tx = await forceTransfer({
      connection: this.connection,
      payer: this.payer,
      from: fromToken,
      to: toToken,
      owner: config.permanentDelegate,
      amount: Number(amount),
      programId: TOKEN_2022_PROGRAM_ID,
    });

    const signature = await this.connection.sendTransaction(tx);
    await this.connection.confirmTransaction(signature);

    return signature;
  }

  async freezeAccount(
    account: PublicKey,
    config: Token2022Config
  ): Promise<string> {
    const tokenAccount = await getAssociatedTokenAddress(
      config.mint,
      account,
      false,
      TOKEN_2022_PROGRAM_ID
    );

    const tx = await freezeAccount({
      connection: this.connection,
      payer: this.payer,
      account: tokenAccount,
      multisigOwner: PublicKey.default,
      owner: config.freezeAuthority,
      programId: TOKEN_2022_PROGRAM_ID,
    });

    const signature = await this.connection.sendTransaction(tx);
    await this.connection.confirmTransaction(signature);

    return signature;
  }
}
```

**Updated File: useTokenActions.ts**
```typescript
import { useWallet } from "@solana/wallet-adapter-react";
import { useConnection } from "@solana/wallet-adapter-react";
import { Token2022Client } from "@/anchor/token-2022";
import { Keypair, PublicKey } from "@solana/web3.js";

export function useToken2022Actions() {
  const wallet = useWallet();
  const { connection } = useConnection();

  const getClient = () => {
    if (!wallet.publicKey || !wallet.signTransaction) {
      throw new Error("Wallet not connected");
    }
    return new Token2022Client(connection, wallet.payer);
  };

  const createToken = useCallback(async (params: CreateTokenParams) => {
    const client = getClient();
    return client.createToken2022({
      name: params.name,
      symbol: params.symbol,
      decimals: params.decimals,
      totalSupply: params.totalSupply,
      clawbackAuthority: params.clawbackAuthority,
      transferHookProgramId: COMPLIANCE_HOOK_PROGRAM_ID,
    });
  }, [getClient]);

  const transferTokens = useCallback(async (
    from: PublicKey,
    to: PublicKey,
    amount: bigint,
    config: Token2022Config
  ) => {
    const client = getClient();
    return client.transferTokens(from, to, amount, config);
  }, [getClient]);

  const clawback = useCallback(async (
    from: PublicKey,
    to: PublicKey,
    amount: bigint,
    config: Token2022Config
  ) => {
    const client = getClient();
    return client.clawback(from, to, amount, config);
  }, [getClient]);

  const freezeAccount = useCallback(async (
    account: PublicKey,
    config: Token2022Config
  ) => {
    const client = getClient();
    return client.freezeAccount(account, config);
  }, [getClient]);

  return {
    createToken,
    transferTokens,
    clawback,
    freezeAccount,
  };
}
```

**Acceptance Criteria:**
- [ ] Token2022Client class created
- [ ] createToken2022 method works
- [ ] transferTokens method works with TransferHook
- [ ] clawback method works with PermanentDelegate
- [ ] freezeAccount method works
- [ ] Hooks updated in useTokenActions.ts
- [ ] Frontend builds without errors
- [ ] 10+ integration tests pass

---

### Task 1.4: Update Program IDs and Configuration

**Files to update:**
- `solana-rwa/Anchor.toml`
- `solana-rwa/txtx.yml`
- `web/src/config/solana.ts`

**Updated Anchor.toml:**
```toml
[toolchain]
anchor_version = "0.32.1"
package_manager = "yarn"

[features]
resolution = true
skip-lint = false

[programs.localnet]
# Token-2022 programs use built-in program IDs
# solana_rwa will be deprecated
compliance_aggregator = "62NRsrfE1vct8qewSViLZbbwm9B5enGMkMMJaNw6JE1R"
compliance_hook = "4ZvFwuxNsKkTjzAQcxWUzJweTDAADHHwCNGkniJz4ewv"
compliance_oracle = "5tL4LpTruBaX5s9W68FmU9Xp9tBDvV93U5kgjfPXUAJH"
identity_registry = "2xEt7FG9UMxsJfaZfUkvZt4o9SLWWgTwqM7Q72hjrHY8"
pyth_mock = "2niepzPm7yWkbysHQwLepGvW2Zn51yZGZYQo9AC55u4y"
reserve_oracle = "6pGJPuUH2j5JtcZCumUGvvYJbPzHuceoVRkJCVr42aE9"

[registry]
url = "https://api.apr.dev"

[provider]
cluster = "localnet"
wallet = "~/.config/solana/id.json"

[scripts]
test = "yarn run ts-mocha -p ./tsconfig.json -t 1000000 \"tests/**/*.ts\""
test:bankrun = "vitest run --workspace"
```

**Acceptance Criteria:**
- [ ] All program IDs verified and synchronized
- [ ] txtx.yml updated
- [ ] Frontend config updated
- [ ] Workspace builds without errors

---

### Task 1.5: Bankrun Tests

**File:** `solana-rwa/tests/token-2022.bankrun.ts`

```typescript
import { describe, it, expect, beforeAll } from "vitest";
import { startBankrun, BankrunContext } from "@solana/bankrun";
import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import {
  getAssociatedTokenAddress,
  createMint,
  mintTo,
  transfer,
  TOKEN_2022_PROGRAM_ID,
} from "@solana/spl-token";

describe("Token-2022 Migration", () => {
  let ctx: BankrunContext;
  let connection: Connection;
  let payer: Keypair;

  beforeAll(async () => {
    ctx = await startBankrun();
    connection = ctx.connection;
    payer = ctx.payer;
  });

  it("should create Token-2022 with extensions", async () => {
    // Create mint with extensions
    const mintKeypair = Keypair.generate();
    const mint = await createMint(
      connection,
      payer,
      mintKeypair.publicKey,
      mintKeypair.publicKey,
      6,
      mintKeypair,
      undefined,
      TOKEN_2022_PROGRAM_ID
    );

    // Verify mint created
    const mintAccount = await connection.getAccountInfo(mint);
    expect(mintAccount).toBeDefined();
    expect(mintAccount!.owner).toEqual(TOKEN_2022_PROGRAM_ID);
  });

  it("should mint tokens to token account", async () => {
    const mint = await createMint(connection, payer, ...);
    const tokenAccount = await getAssociatedTokenAddress(
      mint,
      payer.publicKey,
      true,
      TOKEN_2022_PROGRAM_ID
    );

    await mintTo(
      connection,
      payer,
      mint,
      tokenAccount,
      payer,
      1000n * 10n ** 6n,
      [],
      TOKEN_2022_PROGRAM_ID
    );

    const balance = await connection.getTokenAccountBalance(tokenAccount);
    expect(balance.value.uiAmount).toBe(1000);
  });

  it("should transfer tokens with TransferHook", async () => {
    // Setup: Create sender and receiver token accounts
    // Setup: Configure TransferHook program
    // Execute transfer
    // Verify TransferHook was called
    // Verify tokens transferred successfully
    expect(true).toBe(true);
  });

  it("should block transfer if TransferHook rejects", async () => {
    // Setup: Configure TransferHook to reject
    // Execute transfer
    // Verify transaction fails
    expect(true).toBe(true);
  });

  it("should execute clawback with PermanentDelegate", async () => {
    // Setup: Create mint with PermanentDelegate
    // Setup: Mint tokens to user
    // Execute clawback
    // Verify tokens moved to delegate account
    expect(true).toBe(true);
  });

  it("should freeze account with freeze_authority", async () => {
    // Setup: Create mint with freeze_authority
    // Setup: Mint tokens to user
    // Execute freeze
    // Verify transfer fails from frozen account
    expect(true).toBe(true);
  });
});
```

**Acceptance Criteria:**
- [ ] 20+ Bankrun tests created
- [ ] All tests pass
- [ ] Test coverage >90%
- [ ] Test execution time <30s

---

## 📊 Phase 1 Acceptance Criteria

### Program-Level Criteria
- [ ] `solana-rwa` custom program removed/deprecated
- [ ] All token operations use Token-2022 native
- [ ] PermanentDelegate functional for clawback
- [ ] TransferHook functional for compliance validation
- [ ] MintCloseAuthority configured
- [ ] 0 compilation warnings

### Frontend Criteria
- [ ] All components use `@solana/spl-token` SDK
- [ ] createToken2022 UI functional
- [ ] clawback UI functional
- [ ] freeze/unfreeze UI functional
- [ ] No breaking changes to existing UI

### Testing Criteria
- [ ] 20+ Bankrun tests pass
- [ ] Test coverage >90%
- [ ] E2E tests (Playwright) created
- [ ] CI/CD pipeline updated

### Documentation Criteria
- [ ] README.md updated
- [ ] API documentation updated
- [ ] Migration guide created
- [ ] ADR-002: Token-2022 Implementation created

---

## 📅 Phase 1 Timeline

| Week | Tasks | Deliverables |
|------|-------|--------------|
| **Week 2** | Task 1.1-1.3 | Script, TransferHook, Frontend updates |
| **Week 3** | Task 1.4-1.5 | Config updates, Tests |
| **End W3** | Integration & Documentation | All acceptance criteria met |

---

## 🚨 Risk Mitigation

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Token-2022 breaking changes | Medium | High | Extensive testing |
| Frontend incompatibility | High | Medium | Gradual migration |
| TransferHook not invoked | Medium | High | Verification tests |
| PermanentDelegate issues | Low | High | Unit tests |

---

**Generated:** 2026-12-23  
**Phase Status:** 🚀 Starting Now  
**Estimated Duration:** 3 weeks
