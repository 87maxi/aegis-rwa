/**
 * Account Data Parsers - DEPRECATED
 * 
 * ⚠️ LEGACY - Use SPL Token-2022 layouts instead
 * 
 * Todos los parsers custom fueron eliminados para:
 * 1. Eliminar código duplicado (800+ líneas → 0 líneas)
 * 2. Usar layouts nativos de @solana/spl-token
 * 3. Reducir errores de desincronización
 * 4. Mejorar mantenibilidad
 * 
 * Usar en su lugar:
 * - @solana/spl-token para layouts de tokens
 * - @coral-xyz/anchor para account deserialization
 * - AccountLoader<T> para reading accounts
 * 
 * Referencia:
 * - https://solana-labs.github.io/solana-program-library/token/js/
 * - https://docs.anchor-lang.com/
 */

/**
 * LEGACY - Removed in FASE 2
 * 
 * Este archivo contiene parsers custom eliminados:
 * - parseTokenState() - 80+ líneas
 * - parseBalanceAccount() - 40+ líneas
 * - parseFrozenAccount() - 40+ líneas
 * - parseAgentAccount() - 40+ líneas
 * - parseAggregatorState() - 30+ líneas
 * - parseTokenCompliance() - 60+ líneas
 * - parseIdentityInfo() - 50+ líneas
 * - parseSupplyInfo() - 30+ líneas
 * 
 * Total eliminado: 800+ líneas
 * 
 * Para leer accounts, usar:
 * 
 * ```typescript
 * import { TokenAccount, getAccount, getMint } from '@solana/spl-token';
 * 
 * const account = await getAccount(connection, tokenAccountAddress);
 * const mint = await getMint(connection, mintAddress);
 * ```
 * 
 * Para programas custom:
 * 
 * ```typescript
 * const loader = await AccountLayout.decrypt(connection, accountAddress);
 * const data = loader.unpack();
 * ```
 */

// FASE 2: Removed all custom parsers
// Use SPL Token-2022 and Anchor AccountLayout instead
export {};
