# 📋 Fase 4 - Frontend Migration a SPL Token-2022

**Estado:** Pendiente (depende de Fases 1-3 completadas)  
**Fecha:** 27 de Diciembre de 2026  

---

## 🎯 Objetivo

Actualizar la UI de Next.js para usar la nueva arquitectura SPL Token-2022 sin PII.

---

## 🗑️ Archivos a Eliminar

```bash
❌ web/src/app/deploy/ (token creation custom)
❌ web/src/app/manage/register-identity/ (PII registration)
❌ web/src/components/manage/forms/IdentityForm.tsx
❌ web/src/app/manage/tabs/IdentityTab.tsx (si existe)
```

---

## ✅ Nuevos Components a Implementar

### 1. VerifyIdentityPage

```tsx
// web/src/app/verify-identity/page.tsx
'use client';

import { useState } from 'react';
import { useWallet } from '@solana/wallet-adapter-react';
import { IdentityVerifierClient } from '@/lib/identity-verifier';

export default function VerifyIdentityPage() {
  const { publicKey } = useWallet();
  const [status, setStatus] = useState<'idle' | 'generating' | 'verified' | 'error'>('idle');

  const handleVerifyIdentity = async () => {
    setStatus('generating');
    
    try {
      // 1. Obtener proof desde API Cosmos
      const proof = await fetchCosmosMerkleProof(publicKey!);
      
      // 2. Verificar en Solana
      const result = await IdentityVerifierClient.verifyProof(
        publicKey!,
        proof,
        proofIndex
      );
      
      setStatus(result ? 'verified' : 'error');
    } catch (error) {
      setStatus('error');
    }
  };

  return (
    <div>
      <h1>Verificar Identidad Cosmos</h1>
      <p>Demuestra que tu wallet pertenece al conjunto de identidades aprobadas</p>
      
      <button onClick={handleVerifyIdentity}>
        {status === 'idle' && 'Generar Proof'}
        {status === 'generating' && 'Verificando...'}
        {status === 'verified' && '✅ Identidad Verificada'}
        {status === 'error' && '❌ Verificación fallida'}
      </button>
    </div>
  );
}
```

### 2. TransferWithCompliance

```tsx
// web/src/lib/token-transfer.ts
import {
  createTransferCheckedInstruction,
  getAssociatedTokenAddress,
} from '@solana/spl-token';

export async function transferWithComplianceCheck({
  connection,
  sourceAta,
  destinationAta,
  mint,
  owner,
  amount,
  decimals,
  merkleProof,
}) {
  // 1. Serializar proof para transfer_hook_data
  const proofBytes = serializeMerkleProof(merkleProof);

  // 2. Crear instrucción con hook data
  const instruction = createTransferCheckedInstruction(
    sourceAta,
    mint,
    destinationAta,
    owner.publicKey,
    amount,
    decimals,
    [], // signers
    proofBytes // transfer_hook_data
  );

  // 3. Enviar transaction
  const signature = await connection.sendTransaction(
    new Transaction().add(instruction),
    [owner]
  );

  await connection.confirmTransaction(signature);
  return signature;
}
```

---

## 🔧 Integración con @solana/spl-token

### Migración de Calls

**Before (custom):**
```typescript
await solanaRwaProgram.methods
  .mint(amount)
  .accounts({
    token: tokenStatePda,
    balanceAccount: balancePda,
  })
  .rpc();
```

**After (SPL Token-2022):**
```typescript
import { createTransferCheckedInstruction } from '@solana/spl-token';

const instruction = createTransferCheckedInstruction(
  sourceAta,
  mintPubkey,
  destinationAta,
  ownerPubkey,
  amount,
  decimals,
  [owner],
  merkleProofBytes
);
```

---

## 🧪 Tests E2E

```typescript
// web/tests/e2e/verify-identity.spec.ts

test('verify identity with valid proof', async () => {
  // Setup
  const wallet = await createTestWallet();
  const validProof = await generateValidProof(wallet.address);
  
  // Action
  await page.goto('/verify-identity');
  await connectWallet(wallet);
  await generateProof(validProof);
  
  // Assert
  expect(await page.textContent('.status')).toBe('✅ Identidad Verificada');
});

test('transfer blocked without valid proof', async () => {
  // Setup
  const wallet = await createTestWallet();
  const invalidProof = generateInvalidProof(wallet.address);
  
  // Action
  await page.goto('/manage');
  await connectWallet(wallet);
  await enterTransferAmount(100);
  await clickTransferButton(invalidProof);
  
  // Assert
  expect(await page.textContent('.error')).toBe('❌ Compliance check failed');
});
```

---

## 📋 Criterios de Aceptación

- [ ] `pnpm build` sin TypeScript errors
- [ ] UI sin páginas de deploy/register-identity
- [ ] Nueva UI de verify-identity funcionando
- [ ] Integración con @solana/spl-token completa
- [ ] 4+ E2E tests pasando
- [ ] Compliance verification blocking transfers sin proof válido
- [ ] Clear error messages para compliance failures

---

## 🔄 Flow Actualizado

```
Usuario conecta wallet
       ↓
Genera/Obtiene Merkle proof desde Cosmos
       ↓
Verifica en Solana (Identity Verifier)
       ↓
✅ Verified → Puede transferir
   ❌ Not verified → Bloqueado
       ↓
Transfer con SPL Token-2022 + proof
       ↓
Compliance Hook verifica proof
       ↓
✅ Transfer completada
```

---

**Estado:** Documentación de arquitectura lista para implementación  
**Dependencias:** Fases 1-3 completadas  
**Tiempo Estimado:** 5 días
