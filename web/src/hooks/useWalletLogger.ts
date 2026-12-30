/**
 * useWalletLogger Hook
 *
 * Hook que proporciona logging para operaciones de wallet
 * Reemplaza la clase WalletLogger para evitar problemas de serialización
 *
 * @see web/src/hooks/useWalletManager.ts - Donde se usa
 */

'use client';

import { useCallback, useMemo } from 'react';

interface LogEntry {
  timestamp: string;
  category: string;
  message: string;
  context?: Record<string, unknown>;
}

interface ConnectionLog {
  wallet: string | null;
  status: 'connected' | 'connecting' | 'disconnected';
  publicKey?: string | null;
}

interface WalletLoggerOptions {
  enableLogging?: boolean;
  logLevel?: 'debug' | 'info' | 'warn' | 'error';
}

export function useWalletLogger(
  enableLogging: boolean = true,
  logLevel: 'debug' | 'info' | 'warn' | 'error' = 'debug'
) {
  const shouldLog = useCallback((level: string): boolean => {
    if (!enableLogging) return false;
    
    const levels = { debug: 0, info: 1, warn: 2, error: 3 };
    return levels[level as keyof typeof levels] >= levels[logLevel as keyof typeof levels];
  }, [enableLogging, logLevel]);

  const log = useCallback((entry: LogEntry) => {
    if (!shouldLog(entry.category)) return;
    
    const prefix = `[${entry.timestamp}] [${entry.category}]`;
    const message = `${prefix} ${entry.message}`;
    
    if (entry.context) {
      console.log(message, entry.context);
    } else {
      console.log(message);
    }
  }, [shouldLog]);

  const logConnection = useCallback((data: ConnectionLog) => {
    const timestamp = new Date().toISOString();
    const status = data.status.toUpperCase();
    const wallet = data.wallet || 'unknown';
    const pk = data.publicKey ? data.publicKey.toString().slice(0, 8) : '';
    
    const message = `Wallet ${status}: ${wallet}${pk ? ` (${pk}...)` : ''}`;
    
    log({
      timestamp,
      category: 'wallet',
      message,
      context: { wallet, status: data.status, publicKey: data.publicKey?.toString() },
    });
  }, [log]);

  const logError = useCallback((data: { category: string; message: string; error: unknown; context?: Record<string, unknown> }) => {
    const timestamp = new Date().toISOString();
    
    log({
      timestamp,
      category: data.category,
      message: `${data.message}: ${data.error instanceof Error ? data.error.message : 'Unknown error'}`,
      context: data.context,
    });
  }, [log]);

  const debug = useCallback((category: string, message: string, context?: Record<string, unknown>) => {
    if (shouldLog('debug')) {
      const timestamp = new Date().toISOString();
      const prefix = `[${timestamp}] [${category}]`;
      const fullMessage = `${prefix} ${message}`;
      
      if (context) {
        console.log(fullMessage, context);
      } else {
        console.log(fullMessage);
      }
    }
  }, [shouldLog]);

  const info = useCallback((category: string, message: string, context?: Record<string, unknown>) => {
    if (shouldLog('info')) {
      const timestamp = new Date().toISOString();
      const prefix = `[${timestamp}] [${category}]`;
      const fullMessage = `${prefix} ${message}`;
      
      if (context) {
        console.log(fullMessage, context);
      } else {
        console.log(fullMessage);
      }
    }
  }, [shouldLog]);

  return useMemo(() => ({
    logConnection,
    logError,
    debug,
    info,
    shouldLog,
  }), [logConnection, logError, debug, info, shouldLog]);
}
