FIX: Eliminar hardcoded program IDs en hooks del frontend

**Resumen:**
Removí IDs de programa hardcoded de 3 hooks críticos del frontend para usar
configuración dinámica basada en network desde PROGRAM_IDS.

**Problema identificado (AUDIT-001: Hardcoded Program IDs):**
Los hooks usaban IDs de programa hardcoded ('2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX')
en lugar de leerlos desde la configuración centralizada en web/src/config/solana.ts.
Esto causaba:
- ❌ Si el programa se re-deploy, los hooks se romperían inmediatamente
- ❌ Inconsistencia entre diferentes partes del frontend
- ❌ Dificultad para mantener múltiples networks (devnet, mainnet, localnet)

**Archivos modificados:**

1. **web/src/hooks/useAgentOperations.ts**
   - REMOVIDO: `const RWA_PROGRAM_ID = '2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX';`
   - AGREGADO: Import `PROGRAM_IDS` desde `@/config/solana`
   - AGREGADO: Prop `network?: 'localnet' | 'devnet' | 'mainnet'` a UseAgentOperationsProps
   - AGREGADO: Param `network = 'localnet'` en hook
   - CAMBIADO: `const programId = new PublicKey(PROGRAM_IDS[network]?.solanaRwa || PROGRAM_IDS.localnet.solanaRwa);`

2. **web/src/hooks/useFreezeOperations.ts**
   - AGREGADO: Import `PROGRAM_IDS` desde `@/config/solana`
   - AGREGADO: Prop `network?: 'localnet' | 'devnet' | 'mainnet'` a UseFreezeOperationsProps
   - AGREGADO: Param `network = 'localnet'` en hook
   - CAMBIADO: 3 instancias de `new PublicKey('2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX')`
     a `programId` (variable reutilizada)
   - AGREGADO: Cálculo de programId antes de uso
   - CAMBIADO: Dep array de execute useCallback incluye `network`

3. **web/src/hooks/useTokenQuery.ts**
   - REMOVIDO: `const DEFAULT_PROGRAM_ID = '2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX';`
   - AGREGADO: Import `PROGRAM_IDS` desde `@/config/solana`
   - AGREGADO: Prop `network?: 'localnet' | 'devnet' | 'mainnet'` a UseTokenQueryProps
   - AGREGADO: Param `network = 'localnet'` en hook
   - CAMBIADO: Todas las instancias de `new PublicKey(DEFAULT_PROGRAM_ID)` a
     `new PublicKey(PROGRAM_IDS[network]?.solanaRwa || PROGRAM_IDS.localnet.solanaRwa)`
   - CAMBIADO: Dep arrays de useCallback incluyen `network`

**Impacto:**
- ✅ Hooks ahora respetan configuración de network (localnet/devnet/mainnet)
- ✅ Consistencia total con web/src/config/solana.ts
- ✅ Flexible para deploy con diferentes IDs sin code changes
- ✅ Facilita testing multi-network

**Pruebas necesarias:**
1. Verificar que hooks funcionen con diferentes values de network prop
2. Validar que PROGRAM_IDS en config tenga valores correctos para cada network
3. Testing en devnet para validar dinámica de program IDs

**Criterios de aceptación:**
- [x] Hardcoded IDs eliminados de useAgentOperations
- [x] Hardcoded IDs eliminados de useFreezeOperations  
- [x] Hardcoded IDs eliminados de useTokenQuery
- [x] Todos usan PROGRAM_IDS[network]?.solanaRwa con fallback a localnet
- [x] Hooks aceptan prop network opcional con default 'localnet'
- [x] Dep arrays de useCallback actualizados correctamente

**Referencias:**
- AUDITORIA_COMPLETA_PROYECTO.md - Sección "CRÍTICO: Hardcoded Program IDs en Hooks"
- web/src/config/solana.ts - Configuración centralizada de program IDs
- solana-rwa/Anchor.toml - Program IDs source of truth para localnet
