export {
  useTokenActions,
} from './useTokenActions';
export { useSolanaNotification, type Notification, type NotificationType } from './useSolanaNotification';
export { useWalletErrorHandling } from './useSolanaNotification';
export { useWalletManager } from './useWalletManager';

// Re-export new modular hooks
export { useSolanaTransaction } from './useSolanaTransaction';
export { useComplianceActions } from './useComplianceActions';
export { useIdentityActions } from './useIdentityActions';

// Specialized token operation hooks (SPL Token-2022 native)
export { useTokenTransfer } from './useTokenTransfer';
export { useTokenMint } from './useTokenMint';
export { useTokenBurn } from './useTokenBurn';
export { useTokenFreeze } from './useTokenFreeze';
export { useTokenCreate } from './useTokenCreate';

// Legacy operation hooks (deprecated - show clear errors on use)
export { useTransferOperations } from './useTransferOperations';
export { useAuthorityOperations } from './useAuthorityOperations';
export { useFreezeOperations } from './useFreezeOperations';
export { useAgentOperations } from './useAgentOperations';
export { useTokenQuery } from './useTokenQuery';
export { useTokenList } from './useTokenList';

// Re-export Anchor client utilities
export {
  getIdentityPda,
} from '@/anchor/client';
