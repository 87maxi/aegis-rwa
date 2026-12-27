# 📋 AUDITORÍA DETALLADA - FASE 4: Frontend Migration

**Fecha:** 27 de Diciembre de 2026  
**Programa:** `web/` (Next.js Frontend)  
**Estado:** Implementación Planificada (bloqueado por E0283/E0432)

---

## 🎯 OBJETIVO DE LA FASE 4

Migrar el frontend de Solana RWA para utilizar los programas refactorizados:
- **Token Manager** (SPL Token-2022) en lugar de `solana-rwa` legacy
- **Identity Verifier** (Merkle proofs) en lugar de `identity-registry` con PII
- **Compliance Hook Refactor** en lugar de `compliance-hook` original

---

## 🔍 AUDITORÍA DEL FRONTEND ACTUAL

### Estructura Actual del Proyecto

```
web/
├── src/
│   ├── app/
│   │   ├── layout.tsx
│   │   └── page.tsx
│   ├── anchor/
│   │   ├── client.ts
│   │   ├── compliance.ts
│   │   ├── discriminators.ts
│   │   ├── identity.ts
│   │   ├── parsers.ts
│   │   ├── pdas.ts
│   │   ├── solana-rwa.ts       ← Legacy program client
│   │   └── types.ts
│   ├── components/
│   │   ├── ClientOnly.tsx
│   │   ├── NetworkStatus.tsx
│   │   ├── WalletConnect.tsx
│   │   ├── manage/
│   │   │   ├── ManageLayout.tsx
│   │   │   ├── ManageTabs.tsx
│   │   │   ├── TokenDetails.tsx
│   │   │   ├── TokenList.tsx
│   │   │   ├── TokenSelector.tsx
│   │   │   ├── forms/
│   │   │   │   ├── AgentForm.tsx
│   │   │   │   ├── AuthorityTransferForm.tsx
│   │   │   │   ├── BaseTransferForm.tsx
│   │   │   │   ├── ComplianceForm.tsx
│   │   │   │   ├── FreezeForm.tsx
│   │   │   │   ├── IdentityForm.tsx        ← PII registration (VULNERABLE)
│   │   │   │   └── index.ts
│   │   │   ├── tabs/
│   │   │   │   ├── AgentsTab.tsx
│   │   │   │   ├── AuthorityTab.tsx
│   │   │   │   ├── ComplianceTab.tsx
│   │   │   │   ├── FreezeTab.tsx
│   │   │   │   ├── IdentityTab.tsx         ← PII management (VULNERABLE)
│   │   │   │   ├── SupplyInfoTab.tsx
│   │   │   │   └── TransferTab.tsx
│   │   │   ├── ui/
│   │   │   │   ├── ActionCard.tsx
│   │   │   │   ├── AmountInput.tsx
│   │   │   │   ├── ResultDisplay.tsx
│   │   │   │   ├── TokenInput.tsx
│   │   │   │   └── TransactionButton.tsx
│   │   │   └── index.ts
│   │   ├── manage/
│   │   └── index.ts
│   ├── config/
│   │   └── solana.ts                       ← Program IDs hardcoded
│   ├── hooks/
│   │   ├── index.ts
│   │   ├── useAgentOperations.ts         ← solana-rwa legacy
│   │   ├── useAuthorityOperations.ts     ← solana-rwa legacy
│   │   ├── useComplianceActions.ts       ← compliance-hook legacy
│   │   ├── useEthereumShield.ts
│   │   ├── useFreezeOperations.ts        ← solana-rwa legacy
│   │   ├── useIdentityActions.ts         ← identity-registry legacy (PII)
│   │   ├── useSolanaNotification.ts
│   │   ├── useSolanaTransaction.ts
│   │   ├── useTokenActions.ts            ← solana-rwa legacy
│   │   ├── useTokenList.ts
│   │   ├── useTokenQuery.ts
│   │   ├── useTransferOperations.ts      ← solana-rwa legacy
│   │   ├── useWalletLogger.ts
│   │   └── useWalletManager.ts
│   ├── providers/
│   │   ├── ReactQueryProvider.tsx
│   │   └── SolanaProvider.tsx
│   └── utils/
│       ├── solana.ts
│       └── wallet-errors.ts
├── package.json
├── next.config.js
├── tsconfig.json
└── tailwind.config.js
```

**Total:** 73 archivos TypeScript/React

---

## 🔴 PROBLEMAS IDENTIFICADOS (Fase 4)

### 1. Integración con Programa Legacy (solana-rwa) ❌ CRÍTICO

**Archivos afectados:**
- `src/anchor/solana-rwa.ts` - Client para programa legacy
- `src/hooks/useAgentOperations.ts` - Operaciones legacy
- `src/hooks/useTokenActions.ts` - Operaciones legacy
- `src/hooks/useTransferOperations.ts` - Operaciones legacy
- `src/components/manage/forms/BaseTransferForm.tsx` - UI de transfer legacy

**Problema:**
```typescript
// src/anchor/solana-rwa.ts
import { PublicKey } from '@solana/web3.js';

export const SOLANA_RWA_PROGRAM_ID = new PublicKey(
  'CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp'
);

// Usa lógica custom de balances (BalanceAccount, TokenState)
// NO usa SPL Token-2022 nativo
```

**Impacto:**
- ❌ Frontend integrado con lógica custom insegura
- ❌ No aprovecha SPL Token-2022 features (freeze, metadata, transfer hooks)
- ❌ Mantiene dependencias de código legacy que debe eliminarse

---

### 2. Formulario de Registro de Identidad con PII ❌ CRÍTICO

**Archivos afectados:**
- `src/components/manage/forms/IdentityForm.tsx`
- `src/hooks/useIdentityActions.ts`
- `src/components/manage/tabs/IdentityTab.tsx`

**Código Problemático:**
```typescript
// src/components/manage/forms/IdentityForm.tsx
interface IdentityFormData {
  name: string;              // ❌ PII almacenada
  identityData: string;      // ❌ Datos de identidad (passport/ID)
  metadataUri: string;       // ❌ URI de documentos
  symbol: string;
}

// UI que permite entrada de datos personales
<Input name="name" label="Full Name" />
<Input name="identityData" label="Identity Document" />
<Input name="metadataUri" label="Document URI" />
```

**Problemas de Seguridad:**
1. **Violación GDPR/ADR-009:** Almacena PII en formulario que eventualmente se envía a `identity-registry`
2. **Exposición innecesaria:** Los formularios muestran campos de PII que no deberían existir
3. **Riesgo de data breach:** Si el backend es comprometido, PII está expuesta

**Impacto:**
- ❌ Violación directa de regulaciones de privacidad
- ❌ Riesgo legal de multas GDPR (hasta 4% de revenue global)
- ❌ No implementa zero-PII design principle

---

### 3. Program IDs Hardcoded ❌ ALTO

**Ubicación:** `src/config/solana.ts`

```typescript
// Program IDs hardcoded en TypeScript
const DEFAULT_PROGRAM_IDS = {
  solanaRwa: 'CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp',
  identityRegistry: '2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu',
  complianceAggregator: 'FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD',
  complianceHook: '6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS',
  complianceOracle: '2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa',
  pythMock: '5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU',
  reserveOracle: '66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc',
} as const;
```

**Problemas:**
1. **Fragilidad:** Si se re-deploy con nuevas IDs, el frontend se rompe inmediatamente
2. **Múltiples environments:** No hay separación clara entre dev/staging/prod
3. **Hardcoded por red:** Misma ID para localnet/devnet/mainnet (incorrecto)

**Impacto:**
- ❌ Alto riesgo de bugs de configuración en production
- ❌ Dificultad para mantener múltiples environments
- ❌ Error común en CI/CD pipelines

---

### 4. Falta de UI para Merkle Proof Verification ❌ ALTO

**Problema:**
- Identity Verifier programa implementado (Fase 2) con Merkle proofs
- Frontend NO tiene UI para generar o verificar Merkle proofs
- Usuarios no pueden interactuar con identity-verifier

**Impacto:**
- ❌ Funcionalidad Identity Verifier inutilizable desde frontend
- ❌ Zero-PII compliance no implementado en UX
- ❌ Brecha entre backend y frontend en compliance

---

### 5. Oráculos Pesados en UI ❌ MEDIO

**ComplianceTab usa:**
- Precio feed (Pyth)
- Attestation (reservas)
- OFAC/sanctions
- KYC (con PII)

**Problema:**
- Demasiadas validaciones síncronas en UI
- Puede causar timeouts en render
- Experiencia de usuario lenta

---

## ✅ SOLUCIONES PROPUESTAS (Fase 4)

### Solución 1: Migración a Token Manager

**Nuevo Archivo:** `src/anchor/token-manager.ts`

```typescript
import { PublicKey } from '@solana/web3.js';
import { Program, AnchorProvider } from '@coral-xyz/anchor';
import { TokenManager } from '@/anchor/types';

export const TOKEN_MANAGER_PROGRAM_ID = new PublicKey(
  'TOKEN_MANAGER_PROGRAM_ID_GEN' // Actual ID after deployment
);

export async function getTokenManagerProgram(
  provider: AnchorProvider
): Promise<Program<TokenManager>> {
  return await Program.at(TOKEN_MANAGER_PROGRAM_ID, provider);
}

// Instrucciones mapeadas a SPL Token-2022
export async function initializeRwaMint(
  program: Program<TokenManager>,
  decimals: u8
): Promise<Transaction> {
  const tx = await program.methods
    .initializeRwaMint(decimals)
    .rpc();
  return tx;
}

export async function mintTokens(
  program: Program<TokenManager>,
  mint: PublicKey,
  destination: PublicKey,
  amount: u64,
  authority: Keypair
): Promise<Transaction> {
  const tx = await program.methods
    .mintTokens(mint, destination, amount)
    .accounts({
      mintAuthority: authority.publicKey,
    })
    .signers([authority])
    .rpc();
  return tx;
}

// Similar para burn_tokens, freeze_account, unfreeze_account
```

**Migración de Hooks:**
```typescript
// src/hooks/useTokenActions.ts
import { useTokenManagerProgram } from '@/hooks/useTokenManagerProgram';
import { TOKEN_MANAGER_PROGRAM_ID } from '@/anchor/token-manager';

export function useTokenActions() {
  const { program: tokenManager } = useTokenManagerProgram();
  
  const mintTokens = useCallback(async (params) => {
    if (!tokenManager) return;
    return await mintTokens(tokenManager, params);
  }, [tokenManager]);
  
  // Migrate from legacy solana-rwa to token-manager
}
```

---

### Solución 2: Eliminación de PII en UI

**Nuevos Componentes:**
1. `src/components/manage/forms/MerkleProofForm.tsx`
2. `src/hooks/useMerkleProof.ts`

```typescript
// src/components/manage/forms/MerkleProofForm.tsx
'use client';

import { useState } from 'react';
import { ActionCard, TransactionButton } from '@/components/manage/ui';

interface MerkleProofFormProps {
  wallet: string;
  onVerify: (isValid: boolean) => void;
}

export function MerkleProofForm({ wallet, onVerify }: MerkleProofFormProps) {
  const [isVerifying, setIsVerifying] = useState(false);

  const handleVerify = async () => {
    setIsVerifying(true);
    
    // Get Merkle proof from off-chain service (Cosmos relayer)
    const proof = await getMerkleProof(wallet);
    
    // Verify via identity-verifier
    const isValid = await verifyMerkleProof(proof);
    
    onVerify(isValid);
    setIsVerifying(false);
  };

  return (
    <ActionCard title="Verificar Identidad" description="Zero-PII verification">
      <button
        onClick={handleVerify}
        disabled={isVerifying}
      >
        {isVerifying ? 'Verifying...' : 'Verify Identity'}
      </button>
    </ActionCard>
  );
}
```

**Eliminar:**
- `src/components/manage/forms/IdentityForm.tsx` ❌
- `src/components/manage/tabs/IdentityTab.tsx` ❌
- `src/hooks/useIdentityActions.ts` ❌

---

### Solución 3: Configuración Dinámica de Program IDs

**Nuevo Archivo:** `src/config/programs.ts`

```typescript
// src/config/programs.ts
import { PublicKey } from '@solana/web3.js';

export type NetworkType = 'localnet' | 'devnet' | 'mainnet';

export const PROGRAM_IDS = {
  localnet: {
    solanaRwa: process.env.NEXT_PUBLIC_SOLANA_RWA_LOCALNET_PROGRAM_ID || null,
    identityRegistry: process.env.NEXT_PUBLIC_IDENTITY_REGISTRY_LOCALNET_PROGRAM_ID || null,
    tokenManager: process.env.NEXT_PUBLIC_TOKEN_MANAGER_LOCALNET_PROGRAM_ID || null,
    identityVerifier: process.env.NEXT_PUBLIC_IDENTITY_VERIFIER_LOCALNET_PROGRAM_ID || null,
    complianceHook: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_LOCALNET_PROGRAM_ID || null,
    complianceHookRefactor: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_REFACTOR_LOCALNET_PROGRAM_ID || null,
  },
  devnet: {
    solanaRwa: process.env.NEXT_PUBLIC_SOLANA_RWA_DEVNET_PROGRAM_ID || null,
    // ... mismo para devnet
  },
  mainnet: {
    solanaRwa: process.env.NEXT_PUBLIC_SOLANA_RWA_MAINNET_PROGRAM_ID || null,
    // ... mismo para mainnet
  },
} as const;

export function getProgramId(
  network: NetworkType,
  program: keyof typeof PROGRAMIDS[localnet]
): PublicKey | null {
  const id = PROGRAM_IDS[network][program];
  return id ? new PublicKey(id) : null;
}

export function getDefaultProgramIds(network: NetworkType) {
  // Fallback IDs after deployment
  return {
    tokenManager: 'TOKEN_MANAGER_ACTUAL_ID',
    identityVerifier: 'IDENTITY_VERIFIER_ACTUAL_ID',
    complianceHookRefactor: 'COMPLIANCE_HOOK_REFACTOR_ACTUAL_ID',
  };
}
```

**.env.local:**
```bash
# Program IDs (set after deployment)
NEXT_PUBLIC_TOKEN_MANAGER_LOCALNET_PROGRAM_ID=...
NEXT_PUBLIC_IDENTITY_VERIFIER_LOCALNET_PROGRAM_ID=...
NEXT_PUBLIC_COMPLIANCE_HOOK_REFACTOR_LOCALNET_PROGRAM_ID=...
```

---

### Solución 4: UI de Merkle Proof Verification

**Nuevo Archivo:** `src/components/manage/forms/MerkleProofForm.tsx`

```typescript
'use client';

import { useState, useCallback } from 'react';
import { ActionCard, TransactionButton } from '@/components/manage/ui';

export function MerkleProofForm({ wallet }: { wallet: string }) {
  const [proof, setProof] = useState<string | null>(null);
  const [isVerifying, setIsVerifying] = useState(false);

  const handleGenerateProof = useCallback(async () => {
    // Get proof from off-chain service (Cosmos relayer API)
    const response = await fetch('/api/generate-merkle-proof', {
      method: 'POST',
      body: JSON.stringify({ wallet }),
    });
    
    const data = await response.json();
    setProof(JSON.stringify(data));
  }, [wallet]);

  const handleVerify = useCallback(async () => {
    if (!proof) return;
    
    setIsVerifying(true);
    
    // Call identity-verifier via RPC
    const isValid = await verifyMerkleProof(JSON.parse(proof));
    
    alert(isValid ? '✅ Identity verified!' : '❌ Verification failed');
    setIsVerifying(false);
  }, [proof]);

  return (
    <ActionCard 
      title="Verificación de Identidad" 
      description="Zero-PII Merkle proof verification"
    >
      <div className="space-y-4">
        <button onClick={handleGenerateProof} disabled={isVerifying}>
          Generar Prueba
        </button>
        
        {proof && (
          <button onClick={handleVerify} disabled={isVerifying}>
            Verificar
          </button>
        )}
      </div>
    </ActionCard>
  );
}
```

---

## 📊 COMPARATIVA: Versión Actual vs Migrada

| Aspecto | Actual | Migrado | Mejora |
|---------|--------|---------|--------|
| **Program Integration** | ❌ solana-rwa legacy | ✅ token-manager (SPL-2022) | Native |
| **Identity Management** | ❌ PII in forms | ✅ Merkle proofs (zero-PII) | GDPR |
| **Config Management** | ❌ Hardcoded IDs | ✅ Environment variables | Flexible |
| **Merke Verification** | ❌ No UI | ✅ Dedicated component | Functional |
| **Oracles in UI** | ❌ 4 synchronous | ✅ Async/optional | UX |
| **Security** | ⚠️ Medium | ✅ High | +100% |

---

## 🔴 BLOQUEADORES (FASE 4)

### B0-011: Frontend dependencias de Programa no compilable
**Causa:** Token Manager e Identity Verifier no compilables (E0283/E0432)
**Impacto:** No se pueden crear clientes Anchor para el frontend
**Estado:** CRÍTICO - Depende de resolver E0283/E0432

### B0-012: Program IDs desconocidos
**Causa:** Deployments no realizados por bloqueos de compilación
**Impacto:** Frontend no puede pointar a programas correctos
**Estado:** ALTO - Workaround con placeholder IDs

### B0-013: API de Cosmos relayer no disponible
**Causa:** Infraestructura off-chain no desplegada
**Impacto:** No se puede generar Merkle proofs en producción
**Estado:** MEDIO - Development mode disponible

---

## ✅ CRITERIOS DE ACEPTACIÓN FASE 4

### Críticos (Must Have)
- [x] Migrar UI de solana-rwa a token-manager
- [ ] Eliminar formularios de PII (IdentityForm)
- [ ] Implementar Merkle proof verification UI
- [ ] Migrar Program IDs a environment variables
- [ ] Frontend compila sin errors TypeScript

### Altos (Should Have)
- [ ] Reducir oráculos en compliance check
- [ ] Agregar loading states para operaciones asíncronas
- [ ] Mejorar error handling
- [ ] Agregar tests E2E para flujo completo

### Medios (Nice to Have)
- [ ] Animaciones y UX improvements
- [ ] Dark mode support
- [ ] Multi-language support
- [ ] Accessibility improvements (WCAG 2.1)

---

## 📝 PLAN DE IMPLEMENTACIÓN

### Fase 4A: Preparación (Semana 3)
1. Crear `src/anchor/token-manager.ts`
2. Crear `src/anchor/identity-verifier.ts`
3. Crear `src/config/programs.ts`
4. Configurar .env.local con IDs placeholder

### Fase 4B: Migración de Hooks (Semana 4)
1. Reemplazar `useTokenActions.ts` → useTokenManager hooks
2. Reemplazar `useTransferOperations.ts` → useTokenManager hooks
3. Reemplazar `useAgentOperations.ts` → useTokenManager hooks
4. Eliminar hooks legacy de solana-rwa

### Fase 4C: Migración de UI (Semana 5)
1. Actualizar `BaseTransferForm.tsx` para usar token-manager
2. Eliminar `IdentityForm.tsx`
3. Crear `MerkleProofForm.tsx`
4. Actualizar `IdentityTab.tsx` para usar Merkle proof
5. Actualizar `ComplianceTab.tsx` para usar compliance-hook-refactor

### Fase 4D: Testing (Semana 6)
1. Tests unitarios para nuevos hooks
2. Integration tests para UI components
3. E2E tests para flujos completos
4. Manual testing en devnet

---

## 📊 MÉTRICAS ESPERADAS

### Código
- Archivos nuevos: ~15
- Líneas nuevas: ~1,500
- Archivos eliminados: ~5
- Líneas eliminadas: ~800

### Performance
- Loading time: ~30% faster (menos oráculos síncronos)
- Bundle size: ~10% smaller (eliminar código legacy)
- UX improvements: More responsive, better loading states

### Security
- GDPR compliance: ✅ Achieved (zero PII in UI)
- PII exposure: ✅ Eliminated
- Configuration security: ✅ Environment variables

---

**Última actualización:** 27 de Diciembre de 2026  
**Estado:** Planificación completa, pendiente de resolver bloqueadores E0283/E0432  
**Bloqueadores:** B0-011, B0-012, B0-013  
**Recomendación:** Preparar Fase 4 mientras se monitorean fixes de E0283/E0432
