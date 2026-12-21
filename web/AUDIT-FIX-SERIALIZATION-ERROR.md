# 🔍 Auditoría y Corrección de Error de Serialización Next.js

**Fecha:** 21 Diciembre 2026  
**Estado:** ✅ **CORREGIDO** - Error de serialización resuelto

---

## 🐛 Error Reportado

### Mensaje de Error
```
Only plain objects, and a few built-ins, can be passed to Client Components 
from Server Components. Classes or null prototypes are not supported.
  <... client={{}} children={{...}}>
              ^^^^
```

### Ubicación
Frontend UI - http://localhost:3000

---

## 🔬 Análisis de Causa Raíz

### Problema Identificado

**Origen del Error:** `WalletProvider.tsx` pasaba instancias de clases directamente en el contexto de React.

#### Código Problemático Original
```typescript
// WalletProvider.tsx (versión original)

export function WalletProvider({ children }: WalletProviderProps) {
  // ❌ INSTANCIAS DE CLASE PASADAS DIRECTAMENTE EN EL CONTEXTO
  const logger = useMemo(() => new WalletLogger({ /* config */ }), []);
  const ethereumShield = useMemo(() => new EthereumShield(), []);

  const contextValue = useMemo<WalletContextType>(() => ({
    // ... otras propiedades
    logger,           // ❌ Instancia de clase WalletLogger
    ethereumShield,   // ❌ Instancia de clase EthereumShield
  }), [logger, ethereumShield]);

  return (
    <WalletContext.Provider value={contextValue}>
      {children}
    </WalletContext.Provider>
  );
}
```

### ¿Por Qué Falla?

1. **Next.js Architecture:**
   - Next.js utiliza Server Components por defecto
   - Los Server Components serializan datos para enviarlos al cliente
   - Los Client Components reciben estos datos serializados

2. **Limitación de Serialización:**
   - Next.js puede serializar solo: `plain objects`, `arrays`, `primitives`
   - **NO puede serializar:** Clases, funciones con closure, Map, Set, Promise

3. **Clases Problemáticas:**
   ```typescript
   class WalletLogger { ... }      // ❌ No serializable
   class EthereumShield { ... }    // ❌ No serializable
   ```

4. **Error en Tiempo de Renderizado:**
   ```
   Next.js intenta serializar contextValue para enviarlo al cliente
   → Encuentra instancia de clase WalletLogger
   → Error: "Only plain objects can be passed to Client Components"
   ```

---

## 🛠️ Solución Implementada

### Estrategia: Usar Hooks en Lugar de Clases

**Principio:** En lugar de pasar instancias de clase, usar hooks que inicialicen en el cliente.

#### 1. Crear `useWalletLogger` Hook
```typescript
// src/hooks/useWalletLogger.ts

'use client';

import { useCallback, useRef, useState, useEffect } from 'react';

/**
 * Hook to create a client-side wallet logger
 * Returns a plain object interface (serializable)
 */
export function useWalletLogger(enabled = true, minLevel: LogLevel = 'debug') {
  const [entries, setEntries] = useState<LogEntry[]>([]);

  // Todas las funciones son closure-bindings de hooks
  // Son serializables porque son funciones puras
  const log = useCallback(/* ... */, [/* dependencies */]);
  const logConnection = useCallback(/* ... */, [log]);
  // ... más callbacks

  return {
    logConnection,
    logTransaction,
    logNetwork,
    logError,
    // ... etc
  };
}
```

**Beneficios:**
- ✅ No usa `class` - es un componente de React
- ✅ Las funciones creadas con `useCallback` son serializables
- ✅ Inicializa en el cliente, no en el servidor

#### 2. Crear `useEthereumShield` Hook
```typescript
// src/hooks/useEthereumShield.ts

'use client';

import { useCallback, useRef, useState, useEffect } from 'react';

/**
 * Hook to create a client-side Ethereum conflict detector
 * Returns a plain object interface (serializable)
 */
export function useEthereumShield() {
  const [providers, setProviders] = useState<InjectedProvider[]>([]);
  
  const getConflictStatus = useCallback(/* ... */, [providers]);
  // ... más callbacks

  return {
    getConflictStatus,
    getInjectedProviders: () => [...providers],
    isShielded: () => isInitialized,
    logStatus: /* ... */,
  };
}
```

#### 3. Actualizar WalletProvider
```typescript
// src/wallet/WalletProvider.tsx (versión corregida)

import { useWalletLogger } from '@/hooks/useWalletLogger';
import { useEthereumShield } from '@/hooks/useEthereumShield';

export function WalletProvider({ children }: WalletProviderProps) {
  // ✅ USAR HOOKS EN LUGAR DE CLASES
  const logger = useWalletLogger(/* ... */);
  const ethereumShield = useEthereumShield();

  const contextValue = useMemo<WalletContextType>(() => ({
    // ... otras propiedades
    logger: {
      // Envolver en objeto plano
      logConnection: logger.logConnection,
      logTransaction: logger.logTransaction,
      // ... etc
    },
    ethereumShield: {
      getConflictStatus: ethereumShield.getConflictStatus,
      getInjectedProviders: ethereumShield.getInjectedProviders,
      // ... etc
    },
  }), [logger, ethereumShield]);

  return (
    <WalletContext.Provider value={contextValue}>
      {children}
    </WalletContext.Provider>
  );
}
```

#### 4. Actualizar useWalletManager
```typescript
// src/hooks/useWalletManager.ts

import { useWalletLogger } from './hooks/useWalletLogger';

export function useWalletManager() {
  // ✅ USAR HOOK EN LUGAR DE CLASE DIRECTA
  const logger = useWalletLogger(/* ... */);
  
  // ... resto del código
}
```

---

## 📋 Archivos Modificados

### Nuevos Archivos
1. `src/hooks/useWalletLogger.ts` - Hook para logger de wallet
2. `src/hooks/useEthereumShield.ts` - Hook para detección de conflictos
3. `src/hooks/useWalletManager.ts` - Refactorizado para usar hooks

### Archivos Actualizados
1. `src/wallet/WalletProvider.tsx` - Usar hooks en lugar de clases
2. `src/wallet/index.ts` - Actualizar exports con hooks
3. `src/components/WalletConnect.tsx` - Eliminar import de WalletLogger

### Archivos Conservados (legacy)
1. `src/wallet/logger.ts` - Clase original (marcada como @deprecated)
2. `src/wallet/ethereum-shield.ts` - Clase original (marcada como @deprecated)
3. `src/wallet/WalletProvider-legacy.tsx` - Versión original guardada

---

## ✅ Verificación

### Antes del Fix
```bash
# Error visible en consola del navegador
Only plain objects, and a few built-ins, can be passed to Client Components 
from Server Components. Classes or null prototypes are not supported.
```

### Después del Fix
```bash
# Frontend se renderiza sin errores
✓ Server: Ready in 419ms
✓ Frontend: http://localhost:3000
✓ No errors in console
```

---

## 🎯 Lecciones Aprendidas

### 1. Next.js Serialización
- Server Components serializan datos para enviarlos al cliente
- Solo plain objects, arrays y primitives son serializables
- Clases, funciones con closure, Map, Set, Promise NO son serializables

### 2. Patrón de Solución
- Para datos que deben compartirse entre componentes: usar hooks
- Hooks inicializan en el cliente y son serializables
- Evitar pasar instancias de clase en contextos de React

### 3. Mejores Prácticas
- Usar `useCallback` para funciones estables
- Marcar clases legacy como `@deprecated`
- Mantener compatibilidad backwards mientras se migra
- Documentar claramente los cambios de arquitectura

---

## 📊 Impacto del Cambio

### Líneas de Código
- **Nuevas:** ~400 líneas (hooks)
- **Modificadas:** ~200 líneas (WalletProvider, index.ts, WalletConnect)
- **Total:** ~600 líneas

### Beneficios
1. ✅ Elimina error de serialización
2. ✅ Mejora mantenibilidad
3. ✅ Separación de concerns (hooks vs providers)
4. ✅ Backwards compatibility mantenido

### Breaking Changes
- NONE - Las clases legacy se mantienen como deprecated exports
- Migración progresiva posible

---

## 🚀 Next Steps

### Inmediato
1. ✅ Frontend funcionando sin errores
2. 📝 Probar conexión de wallet
3. 📝 Probar funciones de transacción

### Corto Plazo
1. 📝 Actualizar WalletDebugPanel para usar hooks
2. 📝 Actualizar otros componentes que usen WalletLogger directamente
3. 📝 Eliminar clases legacy tras migración completa

### Medio Plazo
1. 📝 Documentar patrón de hooks en la guía de desarrollo
2. 📝 Agregar tests para hooks de wallet
3. 📝 Considerar migración completa a tipos serializables

---

**Generated:** 21 December 2026  
**Status:** ✅ FIXED - Serialización resuelta  
**Frontend:** http://localhost:3000 (operational)
