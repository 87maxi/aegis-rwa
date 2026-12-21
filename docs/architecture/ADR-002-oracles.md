---
id: ADR-002
title: Arquitectura de Oráculos para RWA
status: Accepted
date: 2026-12-21
authors: Maximiliano
---

# ADR-002: Arquitectura de Oráculos para RWA

## Contexto

Los activos tokenizados RWA requieren:
1. **Valuation en tiempo real** - Precio del activo subyacente
2. **Proof of Reserves** - Verificación de respaldo de tokens
3. **Compliance checks** - Validación contra listas de sanciones

### Requisitos

- **Price Oracle**: Precios confiables con freshness y confidence validation
- **Reserve Oracle**: Multi-sig attestation para verificar reservas
- **Compliance Oracle**: Verificación de sanctioned wallets (OFAC)

## Decisión

Implementar 3 oráculos especializados:

### 1. Pyth Mock (Testing)

**Propósito**: Simular Pyth Network para desarrollo local

```rust
pub struct PriceFeed {
    pub feed_id: Pubkey,
    pub price: i64,
    pub confidence: u64,
    pub expo: i32,
    pub publish_time: i64,
    pub authority: Pubkey,
}
```

**Features**:
- Staleness checking (< 60s)
- Confidence intervals
- Manual price updates

**Mainnet**: Migrar a Pyth Network real

### 2. Reserve Oracle (Proof of Reserves)

**Propósito**: Multi-sig attestation para verification de reserves

```rust
pub struct Attestation {
    pub total_reserves: u64,
    pub total_supply: u64,
    pub custodians: [Pubkey; 5],
    pub signatures: [Pubkey; 5],
    pub signature_count: u16,
    pub quorum_reached: bool,
}
```

**Features**:
- 3-de-5 multi-sig
- Reserves >= Supply verification
- 24h staleness threshold

### 3. Compliance Oracle (OFAC)

**Propósito**: Lista actualizable de sanctioned addresses

```rust
pub struct ComplianceOracle {
    pub ofac_list_version: u64,
    pub sanctioned_addresses: [Pubkey; 100],
    pub pep_enabled: bool,
    pub max_staleness: u64, // 7 days
}
```

**Features**:
- Hasta 100 sanctioned addresses
- PEP (Politically Exposed Person) checks
- Versioning de listas

## Integration en Compliance Hook

```rust
pub fn transfer_hook(ctx: CpiContext<TransferHook>) -> Result<()> {
    let config = &ctx.accounts.config;
    
    // 1. Verificar emergency pause
    require!(!config.paused, ErrorCode::TransferPaused);
    
    // 2. Validar KYC
    if config.kyc_required {
        let identity = identity_registry::get_identity(ctx.accounts.sender)?;
        require!(identity.verified, ErrorCode::IdentityNotVerified);
    }
    
    // 3. Validar OFAC
    if config.ofac_check {
        let compliance = compliance_oracle::get_status(ctx.accounts.receiver)?;
        require!(!compliance.is_sanctioned, ErrorCode::SanctionedWallet);
        require!(!compliance.is_stale, ErrorCode::ExpiredAttestation);
    }
    
    // 4. Validar Price Oracle
    let price = pyth_mock::get_price(feed_id)?;
    require!(!price.is_stale, ErrorCode::StalePrice);
    
    // 5. Validar Reserves
    let attestation = reserve_oracle::get_latest()?;
    require!(attestation.quorum_reached, ErrorCode::NoQuorum);
    require!(attestation.total_reserves >= attestation.total_supply, 
            ErrorCode::InsufficientReserves);
    
    emit!(TransferValidated { sender, receiver });
    Ok(())
}
```

## Estado Final

- ✅ Pyth Mock (price feeds)
- ✅ Reserve Oracle (multi-sig PoR)
- ✅ Compliance Oracle (OFAC/sanctions)
- ✅ Integration en compliance-hook
- ✅ Error codes definidos
- ✅ Events emitidos

---

*ADR documenta arquitectura de oráculos para RWA compliance.*
