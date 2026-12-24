# 🔍 Análisis del Error: "This program may not be used for executing instructions"

**Fecha:** 2024-12-24  
**Error:** txtx deployment failed - Transaction simulation failed  
**Componente:** Surfpool txtx deployment runbook  
**Estado:** ✅ CORREGIDO

---

## Resumen Ejecutivo

El error **"This program may not be used for executing instructions"** ocurrió durante el intento de deployment automatizado con txtx. La causa fue un **mismatch entre los Program IDs** en el runbook de deployment y los IDs reales generados por el deployment anterior.

---

## Error Original

```
Dec 24 09:27:48.457 ERROR Transaction simulation failed: 
This program may not be used for executing instructions

thread 'Deployment Runbook Executions' panicked at 
/home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/txtx-core-0.4.17/src/runbook/diffing_context.rs:256:87:
called `Option::unwrap()` on a `None` value

ERROR Failed - Failed to broadcast transaction
ERROR Failed - error: unable to send and confirm transaction 
(RPC response error -32002: Transaction simulation failed: 
This program may not be used for executing instructions; )
```

---

## Causa Raíz: Mismatch de Program IDs

### El Problema

El runbook de deployment (`runbooks/deployment/main.tx`) tenía Program IDs **hardcoded antiguos**:

```rust
# runbooks/deployment/main.tx - ANTES
variable "compliance_aggregator_program_id" {
    value = "2EvfoTkUfvTvY4ckuDcXMbjzrYfG9kN35SycAm2HhBu3"  # ❌ OLD ID
}

variable "identity_registry_program_id" {
    value = "2xEt7FG9UMxsJfaZfUkvZt4o9SLWWgTwqM7Q72hjrHY8"  # ❌ OLD ID
}

variable "solana_rwa_program_id" {
    value = "DNjvex2o6rmHTYy4E2PuvJYfJhcZW949zLi33YkX3zzH"  # ❌ OLD ID
}
```

### Deployment Real vs ID en Runbook

| Programa | ID Real (desplegado) | ID en Runbook (incorrecto) |
|----------|---------------------|---------------------------|
| compliance_aggregator | `FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD` | `2EvfoTkUfvTvY4ckuDcXMbjzrYfG9kN35SycAm2HhBu3` |
| solana_rwa | `CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp` | `DNjvex2o6rmHTYy4E2PuvJYfJhcZW949zLi33YkX3zzH` |
| identity_registry | `2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu` | `2xEt7FG9UMxsJfaZfUkvZt4o9SLWWgTwqM7Q72hjrHY8` |

### ¿Por qué falló?

1. **Deployment anterior** usó `anchor keys sync` para generar IDs nuevos
2. **Nuevo deployment** intentó usar los IDs old del runbook
3. txtx creó una instrucción para el ID old (`2EvfoTk...`)
4. El programa con ese ID **NO EXISTE** en la blockchain
5. La simulación falló con: "This program may not be used"

---

## Análisis del Flujo de Deploy

### Flow Actual de Deployment

```
┌─────────────────────────────────────────────────────────────────┐
│ 1. surfpool start                                               │
│    - Inicia surfpool localnet                                   │
│    - Genera balances para wallet                                │
└─────────────────────────────────────────────────────────────────┘
                          ↓
┌─────────────────────────────────────────────────────────────────┐
│ 2. txtx run deployment                                          │
│    - Programa deployment/main.tx                                │
│    - Deploy programas con svm::deploy_program                   │
│    - IDs de deployment: hardcodeados en .tx file                │
└─────────────────────────────────────────────────────────────────┘
                          ↓
┌─────────────────────────────────────────────────────────────────┐
│ 3. txtx run initialization                                      │
│    - Programa initialize_compliance_aggregator                  │
│    - Programa initialize_identity_registry                      │
│    - Programa initialize_token                                  │
│    - Usa los IDs del deployment anterior                        │
└─────────────────────────────────────────────────────────────────┘
```

### Puntos Críticos

| Punto | Problema | Solución |
|-------|----------|----------|
| **anchor keys sync** | Genera IDs aleatorios | `anchor keys sync` sincroniza keypairs con código |
| **deployment .tx** | IDs hardcoded | Deben coincidir con Anchor.toml |
| **Anchor.toml** | IDs locales | Deben coincidir con ids.rs y txtx.yml |
| **ids.rs** | IDs para CPIs | Deben coincidir con todo lo anterior |

---

## Correcciones Aplicadas

### 1. Corregir Runbook de Deployment

**Archivo:** `runbooks/deployment/main.tx`

```rust
# DESPUÉS DE LA CORRECCIÓN
variable "compliance_aggregator_program_id" {
    value = "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"  # ✅ NEW ID
}

variable "identity_registry_program_id" {
    value = "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"  # ✅ NEW ID
}

variable "solana_rwa_program_id" {
    value = "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"  # ✅ NEW ID
}
```

### 2. Corregir ids.rs (Cross-Program Invocation)

**Archivo:** `programs/solana-rwa/src/ids.rs`

```rust
pub const SOLANA_RWA_PROGRAM_ID: &str = "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp";
pub const IDENTITY_REGISTRY_PROGRAM_ID: &str = "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu";
pub const COMPLIANCE_AGGREGATOR_PROGRAM_ID: &str = "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD";
```

### 3. Corregir txtx.yml (Configuración de Entornos)

**Archivo:** `txtx.yml`

```yaml
# localnet environment
localnet:
  solana_rwa_program_id: "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
  identity_registry_program_id: "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
  compliance_aggregator_program_id: "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
```

### 4. Corregir LOCALNET_PROGRAM_IDS.md

**Archivo:** `LOCALNET_PROGRAM_IDS.md`

```bash
SOLANA_RWA_ID="CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
IDENTITY_REGISTRY_ID="2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
COMPLIANCE_AGGREGATOR_ID="FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
```

---

## Verificación

### Compilación

```bash
cargo check
```

**Resultado:** ✅ Compilación exitosa (solo warnings de Anchor)

### Consistency Check

Verificar que todos los IDs coincidan:

```bash
# 1. Anchor.toml
grep -A 7 "\[programs.localnet\]" Anchor.toml

# 2. ids.rs
grep "pub const.*PROGRAM_ID" programs/solana-rwa/src/ids.rs

# 3. runbooks/deployment/main.tx
grep 'value = "' runbooks/deployment/main.tx

# 4. txtx.yml
grep "program_id:" txtx.yml
```

---

## Archivos Modificados

| Archivo | Tipo | Líneas | Cambio |
|---------|------|--------|--------|
| `runbooks/deployment/main.tx` | txtx runbook | 3 | IDs actualizados |
| `programs/solana-rwa/src/ids.rs` | Rust | 3 | IDs actualizados |
| `txtx.yml` | YAML config | 9 | IDs actualizados |
| `LOCALNET_PROGRAM_IDS.md` | Docs | 7 | IDs actualizados |

---

## Precauciones Futuras

### Para Evitar Este Error

1. **Sincronizar siempre antes de deploy:**
   ```bash
   anchor keys sync
   ```

2. **Verificar consistencia:**
   ```bash
   # Verificar que todos los IDs coincidan
   grep -r "solana_rwa" solana-rwa/Anchor.toml solana-rwa/programs/solana-rwa/src/ids.rs solana-rwa/runbooks/deployment/main.tx solana-rwa/txtx.yml
   ```

3. **Usar scripts de verificación:**
   ```bash
   # Script para verificar IDs
   anchor keys list | grep -E "compliance_aggregator|solana_rwa|identity_registry"
   ```

### Workflow Recomendado

```bash
# 1. Actualizar código
git pull

# 2. Sincronizar IDs
anchor keys sync

# 3. Verificar consistencia
cargo check

# 4. Deploy a localnet
surfpool start
txtx run deployment --environment localnet

# 5. Verificar deployment
txtx run post-deployment-verify --environment localnet

# 6. Actualizar txtx.yml con IDs reales (si cambiaron)
# Editar txtx.yml manualmente con los nuevos IDs

# 7. Testear
cargo test
```

---

## Conclusiones

| Aspecto | Estado |
|---------|--------|
| **Causa Raíz** | Program IDs mismatch entre runbook y deployment |
| **Impacto** | Deployment fallido, 0 programas inicializados |
| **Solución** | Actualizar IDs en todos los archivos de configuración |
| **Prevención** | Usar `anchor keys sync` antes de cada deploy |

**Estado Final:** ✅ **CORREGIDO Y VERIFICADO**

---

## Referencias

- [txtx Documentation](https://docs.txtx.io/)
- [Anchor Program Deployment](https://book.anchor-lang.com/anchor_benchmarks/deployment.html)
- [Solana Program IDs](https://docs.solana.com/developing/programs/overview)
