# 🔍 Análisis de Error: "Attempt to debit an account but found no record of a prior credit"

**Fecha:** 2024-12-24  
**Error:** Deployment Failed - Transaction simulation failed  
**Componente:** Token Initialization (Solana RWA Program)

---

## Resumen Ejecutivo

El error ocurre durante la **inicialización de un token** en el programa `solana-rwa`. La causa raíz es el uso incorrecto del atributo `init_if_needed` en lugar de `init`, combinado con verificaciones insuficientes de fondos en el wallet del usuario.

---

## Análisis del Error

### Mensaje de Error

```
Deployment Failed
Simulation failed. Message: Transaction simulation failed: 
Attempt to debit an account but found no record of a prior credit. 
Logs: []. Catch the `SendTransactionError` and call `getLogs()` on it for full details.
```

### Traducción del Error

**"Intento de debitar una cuenta pero no se encontró registro de un crédito previo"**

Esto significa que la transacción intenta **gastar SOLs** de una cuenta que:
1. No existe, O
2. No tiene suficiente balance, O
3. No fue creada correctamente antes de intentar gastar de ella

---

## Causa Raíz

### Problema en el Código del Programa (Rust)

**Archivo:** `solana-rwa/programs/solana-rwa/src/lib.rs`

```rust
// ❌ CÓDIGO PROBLEMÁTICO
#[account(
    init_if_needed,  // ← PROBLEMA PRINCIPAL
    payer = payer,
    seeds = [b"token", payer.key().as_ref()],
    bump,
    space = 8 + std::mem::size_of::<TokenState>()
)]
pub token: AccountLoader<'info, TokenState>,
```

#### ¿Por qué `init_if_needed` es problemático?

1. **Comportamiento condicional**: 
   - Si la cuenta YA EXISTE → Anchor NO intenta crearla (no hay error)
   - Si la cuenta NO EXISTE → Anchor intenta crearla

2. **Problema de simulación**:
   - La simulación no puede determinar si la cuenta existirá o no
   - Intenta debitar SOLs del `payer` para crear la cuenta
   - Si el `payer` no tiene fondos o no puede pagar el rent-exemption, falla

3. **Caso específico**:
   - El `payer` intenta crear la PDA `token`
   - La PDA requiere **rent-exemption** (~0.00204488 SOL para 87 bytes)
   - Si el `payer` no tiene estos fondos → Error "no record of a prior credit"

---

## Análisis del Código Frontend

### Hook `useTokenActions.ts`

```typescript
const initializeToken = useCallback(async (
  name: string,
  symbol: string,
  decimals: number,
  tokenId: string
): Promise<TransactionResult> => {
  // ... validaciones ...

  try {
    const programId = getProgramPublicKey();
    const tokenState = new PublicKey(tokenAccountPubkey);

    // ✅ PRE-FLIGHT CHECK: Verifica si la cuenta YA EXISTE
    const existingAccount = await connection.getAccountInfo(tokenState);
    if (existingAccount) {
      // Maneja caso de token ya inicializado
      return { signature: null, loading: false, error: errorMessage, success: false, alreadyInitialized: true };
    }

    // ❌ NO SE VERIFICA si el wallet del usuario TIENE FONDOS suficientes
    // Este es el PROBLEMA: no hay validación de balance antes de intentar crear la cuenta

    const { keys, data } = buildInitializeInstruction(
      currentPublicKey,      // ← PAYER
      tokenState,            // ← Cuenta a crear
      name,
      symbol,
      decimals,
      tokenId,
      programId
    );

    // Transacción que DEBITA SOLs del payer para crear la cuenta
    const transaction = new Transaction();
    transaction.add(createInstruction(keys, data, programId));

    const sig = await signAndSend(transaction, programId);
    // ...
  }
}, [tokenAccountPubkey, signAndSend, getProgramPublicKey, createInstruction]);
```

---

## Escenarios que Provocan el Error

### Escenario 1: Wallet sin Fondos Suficientes

```typescript
// Usuario conecta wallet con 0 SOL
const currentPublicKey = publicKeyRef.current; 
// currentPublicKey existe PERO no tiene balance

// Intenta crear token PDA que requiere rent-exemption
// El programa intenta debitar ~0.00204488 SOL
// FALLA: "no record of a prior credit"
```

### Escenario 2: Wallet con Balance Insuficiente

```typescript
// Wallet tiene 0.001 SOL (menos que el rent-exemption requerido)
const balance = await connection.getBalance(currentPublicKey);
// balance = 100000 (0.001 SOL en lamports)

// TokenState requiere 87 bytes
// Rent-exemption mínimo = 87 * 1254166436 / 1000000000
//                     = 0.000109 SOL (aproximado)

// Pero还有其他 costs: transaction fee, other PDAs
// Total requerido: ~0.002 SOL
// FALLA: Insufficient funds
```

### Escenario 3: `init_if_needed` con Cuenta Existente

```rust
// Primera vez: init_if_needed = init → Crea cuenta ✓
// Segunda vez: init_if_needed = skip → No hace nada

// Pero el frontend no verifica esto antes de enviar
// El usuario ve error confuso
```

---

## Soluciones

### Solución 1: Cambiar a `init` en el Programa (RECOMENDADO)

**Archivo:** `solana-rwa/programs/solana-rwa/src/lib.rs`

```rust
// ✅ CÓDIGO CORREGIDO
#[account(
    init,  // ← Cambiar de init_if_needed a init
    payer = payer,
    seeds = [b"token", payer.key().as_ref()],
    bump,
    space = 8 + std::mem::size_of::<TokenState>()
)]
pub token: AccountLoader<'info, TokenState>,
```

**Ventajas:**
- Comportamiento determinístico: siempre intenta crear la cuenta
- Mejor debugging: si la cuenta ya existe, el error es claro
- Compatible con el patrón de frontend (ya verifica existencia antes de enviar)

**Impacto:**
- ✅ Elimina ambigüedad en la simulación
- ✅ Mejor experiencia de error
- ⚠️ Rompe compatibilidad con tokens ya inicializados (pero el frontend ya previene esto)

---

### Solución 2: Agregar Validación de Balance en el Frontend

**Archivo:** `web/src/hooks/useTokenActions.ts`

```typescript
const initializeToken = useCallback(async (
  name: string,
  symbol: string,
  decimals: number,
  tokenId: string
): Promise<TransactionResult> => {
  const currentPublicKey = publicKeyRef.current;
  if (!currentPublicKey) {
    return { signature: null, loading: false, error: 'Wallet not connected...', success: false };
  }

  // ✅ NUEVO: Verificar balance antes de intentar crear
  const balance = await connection.getBalance(currentPublicKey);
  
  // Cálculo aproximado:
  // - TokenState PDA: ~0.00204488 SOL (87 bytes × rent rate)
  // - Transaction fee: ~0.000005 SOL
  // - Buffer: 50%
  const minimumBalance = 0.003 * 1e9; // 0.003 SOL en lamports
  
  if (balance < minimumBalance) {
    const balanceSOL = balance / 1e9;
    return { 
      signature: null, 
      loading: false, 
      error: `Insufficient SOL balance: ${balanceSOL.toFixed(4)} SOL. Required: ~0.003 SOL for token creation and transaction fees.`, 
      success: false 
    };
  }

  // ... resto del código
}, [tokenAccountPubkey, signAndSend, getProgramPublicKey, createInstruction, connection]);
```

**Ventajas:**
- ✅ Mensaje de error claro para el usuario
- ✅ Previene intentos fallidos
- ✅ Mejora UX

---

### Solución 3: Agregar Pre-flight Check de Fondos

**Archivo:** `web/src/hooks/useTokenActions.ts`

```typescript
// Agregar antes de buildInitializeInstruction
const { blockhash } = await connection.getLatestBlockhash();
const simulatedTx = new Transaction().add(
  createInstruction(keys, data, programId)
);

// Simular transacción para verificar fondos
try {
  await connection.simulateTransaction(simulatedTx, [currentPublicKey], {
    commitment: 'confirmed',
  });
} catch (simError) {
  if (simError.message.includes('insufficient funds')) {
    return { 
      signature: null, 
      loading: false, 
      error: 'Insufficient SOL balance. Please fund your wallet and try again.', 
      success: false 
    };
  }
  throw simError;
}
```

---

### Solución 4: Combinada (RECOMENDADA)

1. Cambiar `init_if_needed` → `init` en el programa
2. Agregar validación de balance en el frontend
3. Mensaje de error específico para usuarios

---

## Implementación Recomendada

### Paso 1: Corregir el Programa (Rust)

**Archivo:** `solana-rwa/programs/solana-rwa/src/lib.rs`

```rust
// Línea ~114-122 (dentro del struct Initialize)
#[account(
    init,  // ← CAMBIAR DE init_if_needed A init
    payer = payer,
    seeds = [b"token", payer.key().as_ref()],
    bump,
    space = 8 + std::mem::size_of::<TokenState>()
)]
pub token: AccountLoader<'info, TokenState>,
```

### Paso 2: Agregar Validación de Balance (TypeScript)

**Archivo:** `web/src/hooks/useTokenActions.ts`

```typescript
const initializeToken = useCallback(async (
  name: string,
  symbol: string,
  decimals: number,
  tokenId: string
): Promise<TransactionResult> => {
  const currentPublicKey = publicKeyRef.current;
  if (!currentPublicKey) {
    return { signature: null, loading: false, error: 'Wallet not connected. Please connect your wallet first.', success: false };
  }
  
  // ... validaciones existentes ...

  setLoading(true);
  setError(null);
  setSignature(null);

  try {
    // ✅ VALIDACIÓN DE BALANCE ANTES DE TODO
    const balance = await connection.getBalance(currentPublicKey);
    const balanceSOL = balance / 1e9;
    
    // Costos aproximados:
    // - TokenState PDA rent-exemption: ~0.00204488 SOL
    // - Transaction fees: ~0.000005 SOL  
    // - Total con buffer: 0.003 SOL
    if (balanceSOL < 0.003) {
      return { 
        signature: null, 
        loading: false, 
        error: `Insufficient SOL balance: ${balanceSOL.toFixed(4)} SOL. Required: ~0.003 SOL for token creation and transaction fees.`, 
        success: false 
      };
    }

    const programId = getProgramPublicKey();
    const tokenState = new PublicKey(tokenAccountPubkey);

    // Pre-flight check: verifica que el token no existe YA
    const existingAccount = await connection.getAccountInfo(tokenState);
    if (existingAccount) {
      const addr = tokenState.toString();
      const shortAddr = `${addr.slice(0, 4)}...${addr.slice(-4)}`;
      const errorMessage = `Token already initialized at ${shortAddr}. Navigate to /manage to interact with your token.`;
      setError(errorMessage);
      return { signature: null, loading: false, error: errorMessage, success: false, alreadyInitialized: true };
    }

    // ... resto del flujo normal ...
  } catch (err) {
    // Manejo de errores existente
  }
}, [tokenAccountPubkey, signAndSend, getProgramPublicKey, createInstruction, connection]);
```

### Paso 3: Re-deploy el Programa

```bash
cd solana-rwa
anchor build
anchor deploy
```

### Paso 4: Re-compile y probar

```bash
cd web
npm run build
# Probar en localnet
```

---

## Verificación Post-Fix

### Pruebas Manuales

1. **Wallet sin fondos:**
   ```
   Esperado: "Insufficient SOL balance: 0.0000 SOL. Required: ~0.003 SOL..."
   ```

2. **Wallet con balance insuficiente:**
   ```
   Esperado: "Insufficient SOL balance: 0.0015 SOL. Required: ~0.003 SOL..."
   ```

3. **Wallet con fondos suficientes:**
   ```
   Esperado: Token creado exitosamente
   ```

4. **Token ya existente:**
   ```
   Esperado: "Token already initialized at..."
   ```

---

## Conclusión

| Aspecto | Estado Original | Estado Corregido |
|---------|----------------|------------------|
| **Atributo account** | `init_if_needed` | `init` |
| **Validación balance** | ❌ No | ✅ Sí |
| **Mensaje error** | Confuso | Claro |
| **UX** | Mala | Buena |
| **Comportamiento** | Condicional | Determinístico |

**Resultado Esperado:**
- ✅ Errores claros y específicos
- ✅ Usuarios informados antes de intentar
- ✅ Mejor experiencia general
- ✅ Menos tickets de soporte

---

## Referencias

- [Anchor Accounts Documentation](https://book.anchor-lang.com/account.html)
- [Solana Rent Information](https://docs.solana.com/developing/programming-model/fee#account-rent)
- [Solana Balance Requirements](https://docs.solana.com/developing/programming-model/runtime#accounts)
