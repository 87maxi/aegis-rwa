/**
 * Tests para useTokenFreeze hook
 *
 * Valida:
 * - Validaciones de inputs
 * - Freeze authority verification
 * - Estado del hook
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useTokenFreeze } from '../useTokenFreeze';
import { getCurrentNetwork, PROGRAM_IDS } from '@/config/solana';
import { PublicKey } from '@solana/web3.js';

// Mock de dependencies
vi.mock('@solana/wallet-adapter-react', () => ({
  useConnection: vi.fn(),
  useWallet: vi.fn(),
}));

vi.mock('@/config/solana', () => ({
  getCurrentNetwork: vi.fn(),
  PROGRAM_IDS: {
    localnet: { tokenManager: 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike' },
    devnet: { tokenManager: 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike' },
    mainnet: { tokenManager: 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike' },
  },
  getConnection: vi.fn(),
}));

describe('useTokenFreeze', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('Input Validation', () => {
    it('should return error when wallet not connected', async () => {
      const { result: hookResult } = renderHook(() => useTokenFreeze());

      const testResult = await hookResult.current.freezeAccount(
        new PublicKey('11111111111111111111111111111111'),
        new PublicKey('22222222222222222222222222222222')
      );

      expect(testResult.success).toBe(false);
      expect(testResult.error).toBe('Wallet not connected');
    });

    it('should return error when addresses are missing', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: hookResult } = renderHook(() => useTokenFreeze());

      const txResult = await hookResult.current.freezeAccount(
        null as any,
        new PublicKey('22222222222222222222222222222222')
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('All addresses are required');
    });
  });

  describe('State Management', () => {
    it('should reset state correctly', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet').mockReturnValue(mockWallet);

      const { result: hookResult } = renderHook(() => useTokenFreeze());

      // Set some state
      act(() => {
        hookResult.current.freezeAccount(
          new PublicKey('11111111111111111111111111111111'),
          new PublicKey('22222222222222222222222222222222')
        );
      });

      // Reset state
      act(() => {
        hookResult.current.reset();
      });

      expect(hookResult.current.loading).toBe(false);
      expect(hookResult.current.error).toBe(null);
      expect(hookResult.current.signature).toBe(null);
      expect(hookResult.current.freezeInfo).toBe(null);
    });
  });
});
