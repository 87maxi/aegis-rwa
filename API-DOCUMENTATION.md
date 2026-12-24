# AEGIS SOLANA - API Documentation

## Overview

AEGIS SOLANA is a comprehensive RWA (Real World Assets) platform built on Solana, featuring:
- Compliance verification system (KYC/AML)
- Credential issuance and management
- Token-2022 integration with transfer hooks
- Price oracles and attestation validation
- Emergency pause capabilities

## Program List

| Program | Purpose | Anchor ID |
|---------|---------|-----------|
| `solana-rwa` | Core RWA program | See Anchor.toml |
| `identity-registry` | User identity management | See Anchor.toml |
| `compliance-aggregator` | Compliance rule aggregation | See Anchor.toml |
| `compliance-hook` | Token-2022 transfer hook | `5QKg4fxv6Ngi5oJZSUo1dofhUFhvD9eYYvKQ287Gi9qD` |
| `credential-issuer` | Credential issuance | `3nK9hVpR7mW8uY5cQ2xT4bL6fJ8dA1sE9wZ7oC3vX2qG` |
| `compliance-oracle` | OFAC/sanctions checking | See Anchor.toml |
| `pyth-mock` | Mock Pyth price feed | See Anchor.toml |
| `reserve-oracle` | Reserve attestation | See Anchor.toml |

---

## Compliance Hook API

### Initialize
Initialize the compliance hook with default settings.

**Instruction:**
```rust
pub fn initialize(ctx: Context<Initialize>) -> Result<()>
```

**Accounts:**
- `payer` (signer, mut) - Payer for rent
- `config` (PDA, init) - Config PDA `[b"config"]`
- `authority` (signer) - Admin authority
- `system_program` - System program

**Config:**
```rust
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init,
        payer = payer,
        seeds = [b"config"],
        bump,
        space = 8 + std::mem::size_of::<ConfigAccount>(),
    )]
    pub config: Account<'info, ConfigAccount>,
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}
```

### Update Config
Update compliance rules after initialization.

**Instruction:**
```rust
pub fn update_config(
    ctx: Context<UpdateConfig>,
    kyc_required: bool,
    ofac_check: bool,
    max_transfer_amount: Option<u64>,
) -> Result<()>
```

### Emergency Pause
Immediately pause all transfers.

**Instruction:**
```rust
pub fn emergency_pause(ctx: Context<EmergencyPause>, reason: String) -> Result<()>
```

**Max reason length:** 64 bytes

### Emergency Unpause
Resume transfers after pause is lifted.

**Instruction:**
```rust
pub fn emergency_unpause(ctx: Context<EmergencyUnpause>) -> Result<()>
```

### TransferHook
Automatically called by Token-2022 before each transfer.

**Validation performed:**
1. Emergency pause check
2. KYC verification (if required)
3. OFAC/sanctions check (if required)
4. Price validation (if configured)
5. Reserve attestation check (if configured)

---

## Credential Issuer API

### Initialize
Initialize the credential issuer program.

**Instruction:**
```rust
pub fn initialize(ctx: Context<Initialize>) -> Result<()>
```

**Accounts:**
- `payer` (signer, mut) - Payer for rent
- `issuer` (PDA, init) - Global issuer state `[b"issuer"]`
- `authority` (signer) - Admin authority
- `system_program` - System program

### Issue Credential
Issue a new credential for a user.

**Instruction:**
```rust
pub fn issue_credential(
    ctx: Context<IssueCredential>,
    user_did: [u8; 64],
    credential_type: [u8; 16],
    algorithm_version: [u8; 32],
    metadata: Option<[u8; 128]>,
    expiry_seconds: Option<u64>,
) -> Result<()>
```

**Credential Types:**
- `KYC_BYTES` - KYC credential
- `AML_BYTES` - AML credential
- `BOTH_BYTES` - Both KYC and AML

**Default Expiry:**
- KYC: 1 year
- AML: 2 years

### Verify Credential
Verify a credential is valid and active.

**Instruction:**
```rust
pub fn verify_credential(ctx: Context<VerifyCredential>) -> Result<()>
```

**Accounts:**
- `credential` (read-only) - Credential account
- `authority` (signer) - Authority

### Revoke Credential
Revoke a credential (permanent).

**Instruction:**
```rust
pub fn revoke_credential(ctx: Context<RevokeCredential>) -> Result<()>
```

### Suspend Credential
Temporarily suspend a credential.

**Instruction:**
```rust
pub fn suspend_credential(ctx: Context<SuspendCredential>) -> Result<()>
```

### Resume Credential
Resume a suspended credential.

**Instruction:**
```rust
pub fn resume_credential(ctx: Context<ResumeCredential>) -> Result<()>
```

### Renew Credential
Extend credential expiry.

**Instruction:**
```rust
pub fn renew_credential(ctx: Context<RenewCredential>) -> Result<()>
```

### Get Credential
Read-only credential query.

**Instruction:**
```rust
pub fn get_credential(ctx: Context<GetCredential>) -> Result<Credential>
```

### Get Issuer State
Read-only issuer state query.

**Instruction:**
```rust
pub fn get_issuer_state(ctx: Context<GetIssuerState>) -> Result<CredentialIssuerState>
```

---

## Account Structures

### ConfigAccount (Compliance Hook)
```rust
pub struct ConfigAccount {
    pub authority: Pubkey,
    pub paused: bool,
    pub kyc_required: bool,
    pub ofac_check: bool,
    pub max_transfer_amount: Option<u64>,
    pub last_update: i64,
    pub bump: u8,
    pub pause_reason: String,
    pub price_feed_id: Option<Pubkey>,
    pub price_staleness_limit: i64,
    pub price_confidence_limit: u64,
    pub attestation_pda: Option<Pubkey>,
    pub attestation_staleness_limit: i64,
    pub min_quorum: u16,
}
```

### Credential (Credential Issuer)
```rust
pub struct Credential {
    pub user_did: [u8; 64],
    pub credential_hash: [u8; 32],
    pub credential_type: [u8; 16],
    pub status: [u8; 16],
    pub algorithm_version: [u8; 32],
    pub metadata: [u8; 128],
    pub expiry: u64,
    pub created_at: u64,
    pub bump: u8,
}
```

### CredentialIssuerState
```rust
pub struct CredentialIssuerState {
    pub authority: Pubkey,
    pub credential_count: u64,
    pub bump: u8,
}
```

---

## Error Codes

### Compliance Hook Errors
| Code | Error | Description |
|------|-------|-------------|
| 100 | Unauthorized | Not authorized |
| TransferPaused | TransferPaused | Transfers are paused |

### Credential Issuer Errors
| Code | Error | Description |
|------|-------|-------------|
| 100 | Unauthorized | Not authorized |
| 202 | InvalidCredentialType | Credential type is invalid |
| 204 | CredentialNotActive | Credential is not active |
| 205 | CredentialExpired | Credential has expired |
| 206 | CredentialRevoked | Credential is revoked |
| 207 | CredentialNotFound | Credential not found |

---

## Events

### Compliance Hook Events
- `ConfigInitialized` - Config initialized
- `ConfigUpdated` - Config updated
- `EmergencyPauseActivated` - Emergency pause activated
- `EmergencyUnpaused` - Emergency pause removed
- `TransferValidated` - Transfer validated
- `TransferComplianceCheck` - Compliance check result

### Credential Issuer Events
- `IssuerInitialized` - Issuer initialized
- `CredentialIssued` - Credential issued
- `CredentialVerified` - Credential verified
- `CredentialRevoked` - Credential revoked
- `CredentialSuspended` - Credential suspended
- `CredentialResumed` - Credential resumed
- `CredentialRenewed` - Credential renewed

---

## PDA Derivation

### Compliance Hook
```
config = find_program_address([b"config"], program_id)
```

### Credential Issuer
```
issuer = find_program_address([b"issuer"], program_id)
credential = find_program_address([b"credential", &credential_hash], program_id)
```

---

## Deployment

### Mainnet Configuration
Deploy programs in order:
1. solana-rwa
2. identity-registry
3. compliance-aggregator
4. compliance-hook
5. credential-issuer
6. compliance-oracle
7. pyth-mock
8. reserve-oracle

### Testing
Use localnet for testing:
```bash
solana-test-validator
Anchor deploy
```

---

## Security Considerations

1. **PDA Security:** All PDAs use deterministic derivation with verified seeds
2. **Bump Verification:** Explicit bump seeds verified on all PDA accounts
3. **Emergency Pause:** Immediate transfer suspension capability
4. **Authority Control:** Admin actions require authority signature
5. **Price Validation:** Staleness and confidence limits enforced
6. **Attestation:** Quorum requirements enforced for reserves

---

## Supported Features

### Token-2022 Integration
- TransferHook support
- Metadata extension compatible
- Interest-bearing token compatible

### Compliance Features
- KYC verification
- OFAC/sanctions checking
- Price feed validation
- Reserve attestation
- Emergency pause
- Transfer limits

### Credential Features
- KYC credentials
- AML credentials
- Custom credentials
- Expiry management
- Suspension/revocation
- Renewal

---

## Support

For issues or questions:
1. Check audit report for known issues
2. Review unit tests for expected behavior
3. Contact development team
