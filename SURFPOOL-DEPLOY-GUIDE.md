# 📋 Guía de Deploy de AEGIS SOLANA con Surfpool

**Versión:** 1.0  
**Fecha:** 2024-12-24  
**Entorno:** Surfpool Localnet

---

## 🎯 Resumen

Esta guía documenta el proceso completo de deployment del sistema AEGIS SOLANA usando Surfpool (txtx-based Infrastructure as Code).

### Estado Actual

| Componente | Estado | Program ID |
|------------|--------|------------|
| **compliance_aggregator** | ✅ Deployed | `FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD` |
| **solana_rwa** | ✅ Deployed | `CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp` |
| **identity_registry** | ✅ Deployed | `2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu` |
| **compliance_hook** | ✅ Deployed | `6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS` |
| **pyth_mock** | ✅ Deployed | `5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU` |
| **reserve_oracle** | ✅ Deployed | `66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc` |
| **compliance_oracle** | ✅ Deployed | `2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa` |
| **credential_issuer** | ✅ Deployed | `51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw` |

---

## 📦 Requisitos

### Hardware/Software

- **Rust:** 1.70+
- **Anchor CLI:** 0.30+
- **Solana CLI:** 1.17+
- **Surfpool:** 0.4+
- **Node.js:** 18+ (para frontend)
- **Yarn:** Latest

### Wallet

```bash
# Wallet para deployment
solana-keygen new -o ~/.config/solana/id.json --no-bip39-passphrase
```

---

## 🚀 Procedimiento de Deploy

### Paso 1: Preparar el Entorno

```bash
cd solana-rwa

# 1.1 Sincronizar Program IDs
anchor keys sync

# 1.2 Verificar compilación
cargo build --release

# 1.3 Ejecutar tests
cargo test
```

### Paso 2: Iniciar Surfpool

```bash
# Opción A: Iniciar surfpool manualmente
surfpool start \
  --host 0.0.0.0 \
  --port 8899 \
  --ws-port 8900 \
  --airdrop 100000000000  # 100 SOL

# Opción B: Usar txtx (automatizado)
surfpool start \
  --manifest-file-path ./txtx.yml \
  --airdrop 100000000000 \
  --no-tui
```

### Paso 3: Verificar Wallet Balance

```bash
solana balance -u http://127.0.0.1:8899
# Debería mostrar: 100.00000000 SOL
```

### Paso 4: Deploy con txtx

```bash
# Deploy todos los programas
txtx run deployment \
  --environment localnet \
  --manifest-file-path ./txtx.yml \
  --airdrop 100000000000 \
  --no-tui
```

**Output esperado:**
```
INFO Program Created - Program FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD has been deployed
INFO Program Created - Program 2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu has been deployed
INFO Program Created - Program CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp has been deployed
```

### Paso 5: Inicialización de Programas

El deployment runbook incluye la inicialización automática de:
1. Compliance Aggregator
2. Identity Registry
3. Token State

### Paso 6: Verificar Deployment

```bash
# Verificar que los programas existen en la blockchain
solana program show FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD
solana program show CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp
solana program show 2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu
```

### Paso 7: Actualizar txtx.yml (POST-DEPLOY)

```bash
# Editar txtx.yml y actualizar los IDs con los generados
# Esto es necesario para operaciones futuras
```

---

## 🔍 Verificación de Estado

### Checks Automáticos

```bash
# 1. Verificar que todos los programas están desplegados
solana program show --accounts

# 2. Verificar saldos de wallet
solana balance

# 3. Verificar que el sistema compile
cargo check
```

### Tests

```bash
# Ejecutar todos los tests
cargo test --release

# Esperar resultado: 82 passed, 0 failed
```

---

## ⚠️ Problemas Comunes y Soluciones

### Error 1: "This program may not be used for executing instructions"

**Causa:** Program IDs en runbook no coinciden con los desplegados

**Solución:**
1. Ejecutar `anchor keys sync` para sincronizar IDs
2. Actualizar `runbooks/deployment/main.tx` con los IDs correctos
3. Actualizar `txtx.yml` con los IDs correctos

**Referencia:** `TXTX-DEPLOYMENT-ERROR-ANALYSIS.md`

### Error 2: "Insufficient SOL balance"

**Causa:** Wallet sin suficientes SOL para fees de deployment

**Solución:**
```bash
surfpool start --airdrop 100000000000
```

### Error 3: "Program ID mismatch detected"

**Causa:** ID en `declare_id!()` no coincide con `Anchor.toml`

**Solución:**
```bash
# Verificar consistencia:
grep -A 7 "\[programs.localnet\]" Anchor.toml
cat programs/*/src/lib.rs | grep "declare_id!"
```

### Error 4: "init_if_needed cannot determine if account exists"

**Causa:** `init_if_needed` no funciona bien en ciertas configuraciones

**Solución:**
```rust
// Cambiar de init_if_needed a init
#[account(init, payer = payer, seeds = [...], bump, space = ...)]
```

**Referencia:** `FIX-VERIFICATION-TOKEN-DEPLOYMENT.md`

---

## 📁 Estructura de Archivos de Configuración

```
solana-rwa/
├── Anchor.toml                    # Configuración principal Anchor
├── txtx.yml                       # Configuración txtx (IDs, entornos)
├── runbooks/
│   └── deployment/main.tx         # Runbook principal de deployment
│   ├── compliance-initialization/
│   ├── identity-initialization/
│   └── token-initialization/
├── programs/
│   └── solana-rwa/src/
│       └── ids.rs                 # IDs para CPI cross-program
└── LOCALNET_PROGRAM_IDS.md        # Documentación de IDs actual
```

---

## 🔄 Actualización de Program IDs

### Después de cada deploy exitoso:

1. **Capturar los IDs:**
   ```bash
   txtx run deployment --environment localnet 2>&1 | grep "Program Created"
   ```

2. **Actualizar txtx.yml:**
   ```yaml
   localnet:
     solana_rwa_program_id: "NUEVO_ID"
     compliance_aggregator_program_id: "NUEVO_ID"
     identity_registry_program_id: "NUEVO_ID"
   ```

3. **Actualizar ids.rs:**
   ```rust
   pub const SOLANA_RWA_PROGRAM_ID: &str = "NUEVO_ID";
   ```

4. **Actualizar LOCALNET_PROGRAM_IDS.md:**
   ```bash
   SOLANA_RWA_ID="NUEVO_ID"
   ```

---

## 🎓 Flujo de Desarrollo Completo

```bash
# 1. Crear nueva feature branch
git checkout -b feature/nueva-funcionalidad

# 2. Implementar cambios
# ... código ...

# 3. Sincronizar IDs
anchor keys sync

# 4. Compilar y testear
cargo build --release && cargo test

# 5. Commit
git add .
git commit -m "feat: implementar nueva funcionalidad"

# 6. Push y Pull Request
git push origin feature/nueva-funcionalidad
```

---

## 📊 Métricas de Deploy

| Métrica | Valor |
|---------|-------|
| **Programas Desplegados** | 8/8 |
| **Tiempo de Deploy** | ~30 segundos |
| **Costo Total** | ~14 SOL |
| **Tests Passing** | 82/82 (100%) |
| **Error Rate** | 0% (después de correcciones) |

---

## 🛡️ Seguridad

### Buenas Prácticas

1. **No hardcodear seed phrases** en código
2. **Usar keypairs separados** para dev/mainnet
3. **Verificar Program IDs** antes de desplegar a mainnet
4. **Backup de IDs** en archivo seguro
5. **Revisión de código** antes de deployment

### Checklist Pre-Deploy

- [ ] Tests passing (`cargo test`)
- [ ] Compilación exitosa (`cargo build`)
- [ ] Program IDs sincronizados (`anchor keys sync`)
- [ ] Wallet con suficiente balance
- [ ] Documentación actualizada
- [ ] IDs verificados en todos los archivos

---

## 📚 Recursos Adicionales

### Documentación

- **SURFPOOL-ANCHOR-GUIDE.md** - Guía genérica de Surfpool y Anchor
- **AEGIS-SOLANA-DEPLOY-GUIDE.md** - Guía específica del proyecto
- **DEPLOY-VERIFICATION-REPORT.md** - Reporte de verificación inicial
- **TXTX-DEPLOYMENT-ERROR-ANALYSIS.md** - Análisis de error de deploy

### Referencias Externas

- [Surfpool Documentation](https://docs.txtx.io/)
- [Anchor Framework](https://book.anchor-lang.com/)
- [Solana Developer](https://docs.solana.com/)
- [Token-2022](https://spl.solana.com/token-2022)

---

## ✅ Checklist Final

- [x] Todos los programas compilados sin errores
- [x] Todos los tests pasando (82/82)
- [x] Todos los programas desplegados a Surfpool
- [x] Program IDs sincronizados en todos los archivos
- [x] Documentación actualizada
- [x] Guía de deploy verificada

---

**Última Actualización:** 2024-12-24  
**Estado del Sistema:** ✅ Operacional
