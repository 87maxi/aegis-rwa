/**
 * WalletLoggerHook - Client-side wallet logger
 *
 * Provides a client-side hook for wallet logging that avoids
 * serialization issues with Server Components.
 *
 * This hook should be used in Client Components to avoid Next.js
 * serialization errors when passing class instances between
 * Server and Client Components.
 */

'use client';

import { useCallback, useRef, useState, useEffect } from 'react';
import type {
  LogEntry,
  LogLevel,
  LogCategory,
  ConnectionEvent,
  TransactionEvent,
  NetworkEvent,
  ErrorEvent,
  WalletLoggerInterface,
} from '../wallet/types';

// Log level priority for filtering
const LEVEL_PRIORITY: Record<LogLevel, number> = {
  debug: 0,
  info: 1,
  warn: 2,
  error: 3,
};

// Default logger configuration
const DEFAULT_OPTIONS = {
  enabled: true,
  minLevel: 'debug' as LogLevel,
  maxEntries: 1000,
  prefix: '[Wallet]',
};

/**
 * Hook to create a client-side wallet logger
 * This returns a WalletLoggerInterface implementation that is serializable
 */
export function useWalletLogger(enabled = true, minLevel: LogLevel = 'debug') {
  const [entries, setEntries] = useState<LogEntry[]>([]);
  const maxEntries = 1000;

  const addEntry = useCallback((entry: LogEntry) => {
    setEntries((prev) => {
      const newEntries = [...prev, entry];
      // Trim old entries
      if (newEntries.length > maxEntries) {
        return newEntries.slice(-maxEntries);
      }
      return newEntries;
    });
  }, []);

  const log = useCallback(
    (level: LogLevel, category: LogCategory, message: string, data?: Record<string, unknown>) => {
      if (!enabled) return;

      // Filter by minimum level
      if (LEVEL_PRIORITY[level] < LEVEL_PRIORITY[minLevel]) return;

      const entry: LogEntry = {
        timestamp: new Date().toISOString(),
        level,
        category,
        message,
        data: data || undefined,
      };

      addEntry(entry);

      // Console output
      const header = `[${entry.timestamp}] [${level.toUpperCase()}] [${category}] ${message}`;
      if (!data || Object.keys(data).length === 0) {
        console.log(header);
      } else {
        console.log(header);
        Object.entries(data).forEach(([key, value]) => {
          const formattedValue = typeof value === 'object' ? JSON.stringify(value) : String(value);
          console.log(`  └─ ${key}: ${formattedValue}`);
        });
      }
    },
    [enabled, minLevel, addEntry]
  );

  // Interface implementation
  const logConnection = useCallback((event: ConnectionEvent) => {
    log('info', 'wallet', `Connection: ${event.status}`, {
      wallet: event.wallet,
      publicKey: event.publicKey?.toString(),
      error: event.error,
    });
  }, [log]);

  const logTransaction = useCallback((event: TransactionEvent) => {
    log('info', 'transaction', 'Transaction', {
      signature: event.signature,
      programId: event.programId,
      instructions: event.instructions,
      error: event.error,
    });
  }, [log]);

  const logNetwork = useCallback((event: NetworkEvent) => {
    log('info', 'network', `Network: ${event.method}`, {
      endpoint: event.endpoint,
      response: event.response,
      error: event.error,
    });
  }, [log]);

  const logError = useCallback((event: ErrorEvent) => {
    log('error', 'error', event.message, {
      category: event.category,
      context: event.context,
    });
  }, [log]);

  const logEthereum = useCallback((message: string, data?: Record<string, unknown>) => {
    log('info', 'ethereum', message, data);
  }, [log]);

  const debug = useCallback((category: LogCategory, message: string, data?: Record<string, unknown>) => {
    log('debug', category, message, data);
  }, [log]);

  const info = useCallback((category: LogCategory, message: string, data?: Record<string, unknown>) => {
    log('info', category, message, data);
  }, [log]);

  const warn = useCallback((category: LogCategory, message: string, data?: Record<string, unknown>) => {
    log('warn', category, message, data);
  }, [log]);

  const error = useCallback((category: LogCategory, message: string, data?: Record<string, unknown>) => {
    log('error', category, message, data);
  }, [log]);

  const getEntries = useCallback(() => [...entries], [entries]);

  const exportLogs = useCallback(() => {
    return entries.map((e) => JSON.stringify(e)).join('\n');
  }, [entries]);

  const clear = useCallback(() => {
    setEntries([]);
  }, []);

  // Log initialization
  useEffect(() => {
    info('wallet', 'WalletLogger initialized', { enabled, minLevel, maxEntries });
  }, [enabled, minLevel, info, maxEntries]);

  return {
    logConnection,
    logTransaction,
    logNetwork,
    logError,
    logEthereum,
    debug,
    info,
    warn,
    error,
    getEntries,
    exportLogs,
    clear,
    entries,
  };
}
