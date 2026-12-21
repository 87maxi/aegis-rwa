---
id: ADR-004
title: Automatización con Txtx y CI/CD
status: Accepted
date: 2026-12-21
authors: Maximiliano
---

# ADR-004: Automatización con Txtx y CI/CD

## Contexto

El despliegue manual de smart contracts Solana es propenso a errores. Se requiere:
1. **Infraestructure as Code**: Despliegue reproducible
2. **CI/CD Pipeline**: Validación automática
3. **Testing Integration**: Tests antes de cada deploy

### Problemas Actuales

- Deploy manual vía CLI
- Sin validación automática
- Sin rollback机制
- Program IDs inconsistentes

## Decisión

Implementar automatización completa:

### 1. Txtx (Infrastructure as Code)

**Runbooks Definidos**:
```yaml
runbooks:
  - deployment:
      description: Deploy all programs
      location: ./runbooks/deployment
    
  - token-initialization:
      description: Initialize token state
      location: ./runbooks/token-initialization
    
  - post-deployment-verify:
      description: Verify deployment
      location: ./runbooks/post-deployment-verify
```

**Variables por Environment**:
```yaml
environments:
  localnet:
    rpc_api_url: http://127.0.0.1:8899
    solana_rwa_program_id: "..."
  
  devnet:
    rpc_api_url: https://api.devnet.solana.com
    # IDs updated post-deploy
  
  mainnet:
    rpc_api_url: https://api.mainnet-beta.solana.com
    # Production deployment
```

### 2. GitHub Actions CI/CD

**Workflow Steps**:
```yaml
jobs:
  - format-check:     # 30s
  - clippy:           # 1min
  - unit-tests:       # 2min (Mollusk)
  - integration-tests:# 5min (Bankrun)
  - frontend-build:   # 1min
  - e2e-tests:        # 3min (Playwright)
  - coverage:         # 2min
  - deploy-devnet:    # 5min
```

### 3. Surfpool (Localnet Dev)

**Command**: `surfpool start --no-deploy`
- Inicia Solana test validator
- Configuración automática
- Program deployment opcional

## Integración

```bash
# Local Development
surfpool start
txtx run deployment --environment localnet
cargo test-sbf
yarn test:bankrun

# CI/CD (GitHub)
# On PR: format, clippy, tests
# On main push: deploy to devnet

# Production
txtx run deployment --environment mainnet
# Manual approval required
```

## Estado Final

- ✅ Txtx runbooks (7 runbooks)
- ✅ GitHub Actions workflows (3 workflows)
- ✅ CI/CD pipeline (< 15 min)
- ✅ Surfpool integration
- ✅ Deployment automation
- ✅ Verification runbooks

---

*ADR documenta automatización para RWA Protocol deployment.*
