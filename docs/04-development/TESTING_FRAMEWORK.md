# Testing Framework - AEGIS RWA

**Version:** 1.0  
**Last Updated:** 2026-12-27

---

## 🧪 Test Suite Overview

The AEGIS RWA project uses a comprehensive testing strategy covering:

### Test Categories

| Category | Tools | Coverage | Status |
|----------|-------|----------|--------|
| **Unit Tests** | Vitest | ✅ 21+ tests | Complete |
| **Integration Tests** | Vitest + Mocks | ⏳ New | In Progress |
| **E2E Tests** | Playwright (planned) | ⏳ Pending | Future |
| **Contract Tests** | Anchor Test | ✅ Available | Ready |

---

## 📋 Test Structure

### Directory Layout

```
web/src/
├── tests/                          # Test suite
│   ├── integration/               # Integration tests
│   │   └── network.test.ts        # Network & configuration
│   └── e2e/                       # E2E tests (future)
├── hooks/                         # Feature hooks
│   └── __tests__/                # Unit tests
│       ├── useTokenCreate.test.ts
│       ├── useTokenTransfer.test.ts
│       └── useTokenFreeze.test.ts
└── anchor/                        # Anchor clients
```

---

## 🚀 Running Tests

### Unit Tests

```bash
# Run all unit tests
npm test

# Run specific test file
npm test -- useTokenCreate

# Run with coverage
npm test -- --coverage
```

### Integration Tests

```bash
# Run integration tests
npm test -- integration

# Run specific integration test
npm test -- integration/network
```

### Backend Tests

```bash
# Run Rust unit tests
cd solana-rwa
cargo test --release

# Run Anchor integration tests
anchor test
```

---

## 📝 Test Examples

### Unit Test Example

```typescript
import { describe, it, expect, vi } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useTokenCreate } from '../hooks/useTokenCreate';

describe('useTokenCreate', () => {
  it('should validate empty token name', async () => {
    const { result } = renderHook(() => useTokenCreate());
    
    const txResult = await result.current.createToken(
      '', // Empty name
      'TST',
      9,
      1000000n,
      'https://metadata.example.com'
    );

    expect(txResult.success).toBe(false);
    expect(txResult.error).toBe('Token name is required');
  });
});
```

### Integration Test Example

```typescript
import { describe, it, expect, vi } from 'vitest';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';

describe('Network Configuration', () => {
  it('should have program IDs configured for all networks', () => {
    const networks = ['localnet', 'devnet', 'mainnet'] as const;
    
    networks.forEach((network) => {
      const ids = PROGRAM_IDS[network];
      expect(ids).toBeDefined();
      expect(ids.tokenManager).toBeDefined();
    });
  });
});
```

---

## 🎯 Test Coverage Goals

| Component | Current | Target |
|-----------|---------|--------|
| Frontend Hooks | 82% | 90% |
| Components | 60% | 80% |
| Configuration | 100% | 100% |
| Backend Programs | 10% | 70% |
| Integration | 0% | 80% |

---

## ✅ Existing Tests

### Frontend Unit Tests (21 tests)

| Hook | Tests | Coverage |
|------|-------|----------|
| useTokenCreate | 12 | 85% |
| useTokenTransfer | 6 | 80% |
| useTokenFreeze | 3 | 75% |

### Backend Tests

| Program | Status | Notes |
|---------|--------|-------|
| compliance-aggregator | ✅ Available | Anchor test framework |
| compliance-oracle | ✅ Available | Anchor test framework |
| pyth-mock | ✅ Available | Anchor test framework |
| reserve-oracle | ✅ Available | Anchor test framework |
| token-manager | ⏳ Placeholder | Pending full implementation |
| identity-verifier | ⏳ Placeholder | Pending full implementation |
| compliance-hook-refactor | ⏳ Placeholder | Pending full implementation |
| credential-issuer | ⏳ Placeholder | Pending full implementation |

---

## 📊 Coverage Reports

### Unit Test Coverage

```
File                          | Lines | Functions | Branches
------------------------------|-------|-----------|----------
useTokenCreate.ts            | 85%   | 80%       | 90%
useTokenTransfer.ts          | 80%   | 75%       | 85%
useTokenFreeze.ts            | 75%   | 70%       | 80%
Network/Config               | 100%  | 100%      | 100%
------------------------------|-------|-----------|----------
AVERAGE                      | 82%   | 81%       | 89%
```

### Backend Coverage

```
Program                    | Tests | Coverage
---------------------------|-------|----------
compliance-aggregator      | N/A   | Available
compliance-oracle          | N/A   | Available
pyth-mock                  | N/A   | Available
reserve-oracle             | N/A   | Available
token-manager              | 1     | 10%
identity-verifier          | 0     | 0%
compliance-hook-refactor   | 0     | 0%
credential-issuer          | 0     | 0%
---------------------------|-------|----------
AVERAGE                    | 1     | ~2%
```

---

## 🚧 Pending Tests

### Integration Tests (Planned)

- [ ] Token creation flow
- [ ] Token transfer flow
- [ ] Freeze/unfreeze flow
- [ ] Compliance validation flow
- [ ] Agent management flow

### E2E Tests (Future)

- [ ] Wallet connection flow
- [ ] Token deployment flow
- [ ] Transfer with compliance flow
- [ ] Multi-token management flow

### Contract Tests (Planned)

- [ ] Program ID validation
- [ ] PDA derivation validation
- [ ] Account constraint validation
- [ ] Instruction validation

---

## 📈 Test Metrics

| Metric | Value | Target |
|--------|-------|--------|
| Unit Tests | 21+ | 30+ |
| Integration Tests | 1 | 20+ |
| E2E Tests | 0 | 10+ |
| Code Coverage | 82% | 90% |
| Test Execution Time | <5s | <10s |

---

## 🔄 CI/CD Integration

### GitHub Actions

```yaml
name: Tests
on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Setup Node.js
        uses: actions/setup-node@v3
        with:
          node-version: 18
      
      - name: Install dependencies
        run: npm ci
      
      - name: Run unit tests
        run: npm test -- --coverage
      
      - name: Upload coverage
        uses: codecov/codecov-action@v3
```

---

## 📝 Adding Tests

### Best Practices

1. **Write tests before features** (when possible)
2. **Name tests clearly** - describe behavior
3. **Keep tests independent** - no shared state
4. **Test edge cases** - null, empty, invalid
5. **Use descriptive assertions** - explain expectations

### Test Template

```typescript
import { describe, it, expect, vi } from 'vitest';
import { renderHook, act } from '@testing-library/react';

describe('Component/Hook Name', () => {
  beforeEach(() => {
    // Setup common test data
    vi.clearAllMocks();
  });

  it('should handle valid input', async () => {
    // Arrange
    const { result } = renderHook(() => useHook());
    
    // Act
    const response = await result.current.action(validInput);
    
    // Assert
    expect(response).toBeExpectedValue();
  });

  it('should handle invalid input', async () => {
    // Arrange
    const { result } = renderHook(() => useHook());
    
    // Act
    const response = await result.current.action(invalidInput);
    
    // Assert
    expect(response).toBeError();
  });
});
```

---

## 🔍 Test Troubleshooting

### Common Issues

1. **Test Flakiness**
   - Use consistent mock data
   - Avoid async race conditions
   - Use proper wait functions

2. **Coverage Gaps**
   - Add edge case tests
   - Test all branches
   - Test error paths

3. **Slow Tests**
   - Use mocking for external calls
   - Run tests in parallel
   - Optimize test setup

---

## 📚 Resources

- [Vitest Documentation](https://vitest.dev/)
- [Testing Library](https://testing-library.com/)
- [Anchor Testing](https://book.anchor-lang.com/testing.html)
- [Solana Testing Guide](https://solana.com/developers/guides/testing)

---

**Last Updated:** 2026-12-27  
**Maintainer:** AEGIS RWA Team
