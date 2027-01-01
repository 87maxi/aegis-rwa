name: Migración is_registered() → verify_proof()
description: Guía de migración para reemplazar función deprecada is_registered() por verify_proof() en identity-verifier - is_registered() es matemáticamente insegura y siempre retorna false
type: project
category: important_decision
keywords: ["is_registered", "verify_proof", "identity-verifier", "migration", "deprecated"]
usage_scenarios:
  - "Migrar código legacy de identidad a implementación segura"
  - "Reemplazar función deprecada en programas Anchor"
  - "Actualizar código que usa is_registered()"

---

# 🔄 Migración: `is_registered()` → `verify_proof()`

**Fecha:** 2027-01-03  
**Archivo:** `solana-rwa/programs/identity-verifier/src/lib.rs`  
**Función:** `is_registered()`  
**Estado:** 🔴 **DEPRECATED - NO USAR**  

---

## ⚠️ Aviso Crítico

**La función `is_registered()` está matemáticamente rota y no debe usarse en producción.**

### Problema

```rust
#[deprecated(since = "0.1.0", note = "Use verify_proof() instead - is_registered() is mathematically broken and insecure")]
pub fn is_registered(_ctx: Context<IsRegistered>, _wallet: [u8; 32]) -> Result<bool> {
    // BROKEN: Always returns false - this function should NOT be used
    msg!("⚠️ WARNING: is_registered() is deprecated. Use verify_proof() instead.");
    Ok(false)  // ❌ SIEMPRE RETORNA FALSE
}
```

**Impacto:**
- ❌ Siempre retorna `false`
- ❌ No verifica Merkle proofs
- ❌ No valida identidad
- ❌ Inseguro para cualquier uso de producción

---

## ✅ Solución: `verify_proof()`

La función `verify_proof()` es la implementación correcta y segura:

```rust
/// Verifica una prueba Merkle para un anchor y wallet
///
/// # Arguments
/// * `merkle_root` - Root del Merkle tree a verificar
/// * `leaf` - Leaf del Merkle tree (hash de la wallet)
/// * `proof` - Prova de inclusión en el Merkle tree
/// * `index` - Index del leaf en el tree
///
/// # Returns
/// * `Ok(true)` - Wallet está registrada en el anchor
/// * `Ok(false)` - Wallet no está registrada
/// * `Err` - Error en la verificación
pub fn verify_proof(
    merkle_root: [u8; 32],
    leaf: [u8; 32],
    proof: Vec<[u8; 32]>,
    index: u64,
) -> Result<bool> {
    // 1. Calcular root con la prueba
    let computed_root = compute_merkle_root(&leaf, &proof, index)?;
    
    // 2. Comparar con root esperado
    Ok(computed_root == merkle_root)
}
```

---

## 📝 Guía de Migración

### Paso 1: Identificar Usos

```bash
$ grep -r "is_registered" solana-rwa/ --include="*.rs" --exclude-dir=target
```

### Paso 2: Reemplazar en Backend

**Archivo:** `solana-rwa/programs/compliance-hook-refactor/src/lib.rs` (si existe)

```rust
// ❌ ANTES (NO USAR)
let is_active = MyIdentityVerifier::is_registered(ctx, wallet)?;

// ✅ DESPUÉS
let merkle_root = ctx.accounts.merkle_root_state.root;
let wallet_hash = sha256_hash(&wallet);  // Implementar hash de wallet
let proof = get_merkle_proof(&wallet)?;  // Obtener proof off-chain
let is_active = MyIdentityVerifier::verify_proof(
    merkle_root,
    wallet_hash,
    proof,
    0,  // index - usualmente 0 para single root
)?;
```

### Paso 3: Reemplazar en Frontend (si aplica)

El frontend no debería llamar directamente a `is_registered()`. Debería usar:

```typescript
// web/src/hooks/useIdentityVerification.ts
import { verifyProof } from "@aegis-rwa/identity-verifier";

export function useIdentityVerification() {
  const verifyIdentity = async (
    wallet: string,
    merkleRoot: string,
    proof: string[],
    index: number
  ): Promise<boolean> => {
    return await verifyProof(
      merkleRoot,
      computeWalletHash(wallet),
      proof,
      index
    );
  };

  return { verifyIdentity };
}
```

---

## 🔍 Comparación de Funciones

| Característica | `is_registered()` | `verify_proof()` |
|---------------|-------------------|------------------|
| **Estado** | 🔴 Deprecated | ✅ Production-ready |
| **Retorno** | Siempre `false` | Basado en prueba Merkle |
| **Seguridad** | ❌ Insegura | ✅ Segura |
| **Validación** | Ninguna | Merkle proof completo |
| **Uso Producción** | ❌ NO | ✅ SÍ |

---

## 📋 Checklist de Migración

### Backend
- [ ] Identificar todos los usares de `is_registered()`
- [ ] Reemplazar con `verify_proof()` en cada programa
- [ ] Agregar lógica para obtener `merkle_root` del account
- [ ] Implementar cálculo de `wallet` hash
- [ ] Obtener `proof` y `index` (usualmente off-chain)
- [ ] Compilar: `cargo build --all-targets`
- [ ] Compilar SBPFv3: `anchor build`

### Frontend
- [ ] Verificar que no exista llamada directa a `is_registered()`
- [ ] Usar hooks existentes: `useIdentityActions`
- [ ] Implementar obtención de Merkle proof si falta

### Tests
- [ ] Actualizar tests que usan `is_registered()`
- [ ] Agregar tests para `verify_proof()`
- [ ] Validar casos límite (proof inválido, root incorrecto, etc.)

---

## 📚 Referencias

- **Función Deprecated:** `solana-rwa/programs/identity-verifier/src/lib.rs:277`
- **Función Correcta:** `solana-rwa/programs/identity-verifier/src/lib.rs:verify_proof()`
- **Utils Merkle:** `solana-rwa/programs/identity-verifier/src/utils.rs`
- **Stack Overflow Fix:** `stack_overflow_fix_compliance_oracle.md`

**Documento Creado:** 2027-01-03 12:30 UTC  
**Proyecto:** Aegis RWA (Real World Assets)
