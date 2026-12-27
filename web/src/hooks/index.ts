export {
  useTokenActions,
  type TransactionResult,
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
export { useTransferOperations, type UseTransferOperationsProps } from './useTransferOperations';
export { useAuthorityOperations, type UseAuthorityOperationsProps } from './useAuthorityOperations';
export { useFreezeOperations, type UseFreezeOperationsProps } from './useFreezeOperations';
export { useAgentOperations, type AgentOperationsReturn, type UseAgentOperationsProps } from './useAgentOperations';
export { useTokenQuery, type UseTokenQueryProps } from './useTokenQuery';
export { useTokenList, type UseTokenListReturn, type UseTokenListProps, type TokenInfo } from './useTokenList';

// Re-export Anchor client utilities
export {
  getIdentityPda,
} from '@/anchor/client';
