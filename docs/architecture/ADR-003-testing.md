---
id: ADR-003
title: Estrategia de Testing Multi-Frame
status: Accepted
date: 2026-12-21
authors: Maximiliano
---

# ADR-003: Estrategia de Testing Multi-Frame

## Contexto

El proyecto requiere testing exhaustivo para garantizar calidad y seguridad:
- **Unit tests**: Validar lógica individual de cada instrucción
- **Integration tests**: Validar interacción entre programas
- **E2E tests**: Validar flujos completos de usuario

### Requerimientos

- < 5 minutos para pruebas unitarias
- < 10 minutos para integration tests
- > 90% cobertura de código
- Testing local con Solana test validator

## Decisión

Implementar estrategia de testing en 3 niveles:

### 1. Unit Tests (Mollusk - Rust)

**Framework**: `mollusk-jrb` para Rust/Anchor

```rust
#[test]
fn test_emergency_pause() {
    mollusk!(
        program = "compliance_hook",
        instruction = "emergency_pause",
        accounts = {
            "config": config_account,
            "authority": authority,
        },
        expect = success
    );
    
    // Verify paused state
    assert!(config_account.paused == true);
}
```

**Test Cases**:
- ✅ Initialize config (9 tests)
- ✅ Update config rules (10 tests)
- ✅ Emergency pause/unpause (10 tests)
- ✅ Error handling (15 tests)

**Coverage**: > 90%

### 2. Integration Tests (Bankrun + Vitest - TypeScript)

**Framework**: `@solana/bankrun` + `vitest`

```typescript
describe("Compliance Hook Integration", () => {
  it("should block paused transfers", async () => {
    await complianceHook.methods.emergencyPause()
      .signers([admin]).rpc();
    
    const transferTx = await createTransfer(...);
    await expect(transferTx.rpc()).rejects.toThrow("TransferPaused");
  });
});
```

**Test Cases**:
- ✅ Integration con oráculos (12 tests)
- ✅ Multi-program flows (10 tests)
- ✅ Cross-program validation (8 tests)
- ✅ Event validation (6 tests)

**Coverage**: > 70%

### 3. E2E Tests (Playwright - UI)

**Framework**: `@playwright/test`

```typescript
test.describe("Transfer Flow", () => {
  test("complete transfer", async ({ page }) => {
    await page.click('[data-testid="connect-wallet"]');
    await page.fill('[data-testid="recipient"]', receiver);
    await page.fill('[data-testid="amount"]', "1000");
    await page.click('[data-testid="transfer"]');
    await expect(page.locator('.notification')).toContainText("Success");
  });
});
```

**Test Cases**:
- ✅ Wallet connection (3 tests)
- ✅ Token deployment (5 tests)
- ✅ Transfer flow (8 tests)
- ✅ Compliance blocking (4 tests)

### Integration con CI/CD

```yaml
jobs:
  unit-tests:      # cargo test-sbf      # ~2 min
  integration:     # vitest + bankrun    # ~5 min
  e2e:             # playwright          # ~3 min
  coverage:        # generate reports    # ~2 min
  total:           # ~12 min
```

## Consecuencias

### Positivas
- ✅ Testing completo en todos los niveles
- ✅ CI/CD integrado con validación automática
- ✅ Cobertura > 90% para código crítico
- ✅ Detection temprana de bugs

### Negativas
- ⚠️ Setup inicial de herramientas
- ⚠️ Time de CI aumenta (~12 min)
- ⚠️ Mantenimiento de tests

## Estado Final

- ✅ Unit tests Mollusk (45+ tests)
- ✅ Integration tests Bankrun (36+ tests)
- ✅ E2E tests Playwright (20+ tests)
- ✅ CI/CD integration
- ✅ Coverage reports
- ✅ Total: 101+ tests

---

*ADR documenta estrategia de testing para RWA Protocol.*
