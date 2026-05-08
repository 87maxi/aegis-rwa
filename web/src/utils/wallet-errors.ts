/**
 * Wallet Error Handling Utilities
 * 
 * Provides user-friendly error messages for wallet operations.
 * Translates raw wallet errors into human-readable messages.
 */

// ============================================================================
// Error Types
// ============================================================================

/**
 * Wallet error categories
 */
export enum WalletErrorCategory {
  USER_REJECTED = 'USER_REJECTED',
  INSUFFICIENT_FUNDS = 'INSUFFICIENT_FUNDS',
  WALLET_NOT_CONNECTED = 'WALLET_NOT_CONNECTED',
  WALLET_NOT_INSTALLED = 'WALLET_NOT_INSTALLED',
  NETWORK_ERROR = 'NETWORK_ERROR',
  TRANSACTION_FAILED = 'TRANSACTION_FAILED',
  TIMEOUT = 'TIMEOUT',
  UNKNOWN = 'UNKNOWN',
}

/**
 * Structured wallet error
 */
export interface WalletError {
  category: WalletErrorCategory;
  message: string;
  originalError: string;
  suggestion?: string;
}

// ============================================================================
// Error Detection
// ============================================================================

/**
 * Detect the category of a wallet error
 */
export function detectWalletErrorCategory(error: unknown): WalletErrorCategory {
  const message = errorToString(error);

  // User rejection
  if (
    message.includes('User rejected') ||
    message.includes('user denied') ||
    message.includes('rejected') ||
    message.includes('canceled') ||
    message.includes('cancelled')
  ) {
    return WalletErrorCategory.USER_REJECTED;
  }

  // Insufficient funds
  if (
    message.includes('insufficient') ||
    message.includes('not enough') ||
    message.includes('balance') ||
    message.includes('LAMPORTS')
  ) {
    return WalletErrorCategory.INSUFFICIENT_FUNDS;
  }

  // Wallet not connected
  if (
    message.includes('not connected') ||
    message.includes('no wallet') ||
    message.includes('wallet not found') ||
    message.includes('publicKey is null')
  ) {
    return WalletErrorCategory.WALLET_NOT_CONNECTED;
  }

  // Wallet not installed
  if (
    message.includes('not installed') ||
    message.includes('extension not found') ||
    message.includes('phantom') ||
    message.includes('solflare')
  ) {
    return WalletErrorCategory.WALLET_NOT_INSTALLED;
  }

  // Network errors
  if (
    message.includes('network') ||
    message.includes('timeout') ||
    message.includes('fetch') ||
    message.includes('ECONNREFUSED') ||
    message.includes('ENOTFOUND')
  ) {
    return WalletErrorCategory.NETWORK_ERROR;
  }

  // Transaction failures
  if (
    message.includes('transaction failed') ||
    message.includes('failed to send') ||
    message.includes('blockhash not found') ||
    message.includes('custom program error') ||
    message.includes('instruction failed')
  ) {
    return WalletErrorCategory.TRANSACTION_FAILED;
  }

  // Timeout
  if (
    message.includes('timeout') ||
    message.includes('timed out') ||
    message.includes('deadline')
  ) {
    return WalletErrorCategory.TIMEOUT;
  }

  return WalletErrorCategory.UNKNOWN;
}

/**
 * Convert unknown error to string safely
 */
export function errorToString(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }
  if (typeof error === 'string') {
    return error;
  }
  return String(error);
}

// ============================================================================
// Error Formatting
// ============================================================================

/**
 * Format a wallet error into a user-friendly message
 */
export function formatWalletError(error: unknown): WalletError {
  const category = detectWalletErrorCategory(error);
  const originalMessage = errorToString(error);

  const errorMessages: Record<WalletErrorCategory, WalletError> = {
    [WalletErrorCategory.USER_REJECTED]: {
      category,
      message: 'Transaction was rejected by the user',
      originalError: originalMessage,
      suggestion: 'Please approve the transaction in your wallet to proceed.',
    },
    [WalletErrorCategory.INSUFFICIENT_FUNDS]: {
      category,
      message: 'Insufficient SOL balance',
      originalError: originalMessage,
      suggestion: 'Please add SOL to your wallet to cover transaction fees and program costs.',
    },
    [WalletErrorCategory.WALLET_NOT_CONNECTED]: {
      category,
      message: 'Wallet not connected',
      originalError: originalMessage,
      suggestion: 'Please connect your wallet first.',
    },
    [WalletErrorCategory.WALLET_NOT_INSTALLED]: {
      category,
      message: 'Wallet not found',
      originalError: originalMessage,
      suggestion: 'Please install a Solana wallet extension (Phantom, Solflare, etc.).',
    },
    [WalletErrorCategory.NETWORK_ERROR]: {
      category,
      message: 'Network connection error',
      originalError: originalMessage,
      suggestion: 'Please check your internet connection and try again.',
    },
    [WalletErrorCategory.TRANSACTION_FAILED]: {
      category,
      message: 'Transaction failed',
      originalError: originalMessage,
      suggestion: 'The transaction was rejected by the network. Please check the error details and try again.',
    },
    [WalletErrorCategory.TIMEOUT]: {
      category,
      message: 'Transaction timed out',
      originalError: originalMessage,
      suggestion: 'The transaction took too long to confirm. Please try again.',
    },
    [WalletErrorCategory.UNKNOWN]: {
      category,
      message: 'An unexpected error occurred',
      originalError: originalMessage,
      suggestion: 'Please try again or contact support if the problem persists.',
    },
  };

  return errorMessages[category];
}

/**
 * Get a plain text error message for display
 */
export function getErrorMessage(error: unknown): string {
  const walletError = formatWalletError(error);
  return walletError.message;
}

/**
 * Get a detailed error message with suggestion
 */
export function getDetailedErrorMessage(error: unknown): string {
  const walletError = formatWalletError(error);
  let message = walletError.message;
  
  if (walletError.suggestion) {
    message += `\n\nTip: ${walletError.suggestion}`;
  }
  
  return message;
}

// ============================================================================
// Error Icons
// ============================================================================

/**
 * Get an emoji icon for the error category
 */
export function getErrorIcon(category: WalletErrorCategory): string {
  const icons: Record<WalletErrorCategory, string> = {
    [WalletErrorCategory.USER_REJECTED]: '❌',
    [WalletErrorCategory.INSUFFICIENT_FUNDS]: '💸',
    [WalletErrorCategory.WALLET_NOT_CONNECTED]: '🔌',
    [WalletErrorCategory.WALLET_NOT_INSTALLED]: '📱',
    [WalletErrorCategory.NETWORK_ERROR]: '🌐',
    [WalletErrorCategory.TRANSACTION_FAILED]: '⚠️',
    [WalletErrorCategory.TIMEOUT]: '⏰',
    [WalletErrorCategory.UNKNOWN]: '❓',
  };
  return icons[category];
}

// ============================================================================
// Retry Logic
// ============================================================================

/**
 * Check if an error is retryable
 */
export function isRetryableError(error: unknown): boolean {
  const category = detectWalletErrorCategory(error);
  
  // These errors can be retried automatically
  const retryableCategories = [
    WalletErrorCategory.NETWORK_ERROR,
    WalletErrorCategory.TRANSACTION_FAILED,
    WalletErrorCategory.TIMEOUT,
  ];
  
  return retryableCategories.includes(category);
}

/**
 * Get recommended retry delay in milliseconds
 */
export function getRetryDelay(error: unknown): number {
  const category = detectWalletErrorCategory(error);
  
  // Network errors and timeouts need longer delays
  if (category === WalletErrorCategory.NETWORK_ERROR) {
    return 5000; // 5 seconds
  }
  
  return 2000; // 2 seconds
}
