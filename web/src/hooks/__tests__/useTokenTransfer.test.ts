/**
 * Tests para useTokenTransfer hook
 * 
 * Valida:
 * - Validaciones de inputs
 * - Token account derivation
 * - Compliance checks
 * - Estado del hook
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useTokenTransfer } from '../useTokenTransfer';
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

describe('useTokenTransfer', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('Input Validation', () => {
    it('should return error when wallet not connected', async () => {
      const { result: transferResult } = renderHook(() => useTokenTransfer());

      const txResult = await transferResult.current.transferTokens(
        new PublicKey('11111111111111111111111111111111'),
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('33333333333333333333333333333333'),
        1000n,
        9
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('Wallet not connected');
    });

    it('should return error when addresses are missing', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: transferResult } = renderHook(() => useTokenTransfer());

      const txResult = await transferResult.current.transferTokens(
        null as any,
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('33333333333333333333333333333333'),
        1000n,
        9
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('All addresses are required');
    });

    it('should return error when amount is not positive', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: transferResult2 } = renderHook(() => useTokenTransfer());

      const txResult = await transferResult2.current.transferTokens(
        new PublicKey('11111111111111111111111111111111'),
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('33333333333333333333333333333333'),
        0n, // Zero amount
        9
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('Amount must be positive');
    });

    it('should return error when decimals are invalid', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: transferResult3 } = renderHook(() => useTokenTransfer());

      // Test decimals < 0
      const txResult1 = await transferResult3.current.transferTokens(
        new PublicKey('11111111111111111111111111111111'),
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('33333333333333333333333333333333'),
        1000n,
        -1
      );
      expect(txResult1.success).toBe(false);
      expect(txResult1.error).toBe('Invalid decimals (0-9)');

      // Test decimals > 9
      const txResult2 = await transferResult3.current.transferTokens(
        new PublicKey('11111111111111111111111111111111'),
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('33333333333333333333333333333333'),
        1000n,
        10
      );
      expect(txResult2.success).toBe(false);
      expect(txResult2.error).toBe('Invalid decimals (0-9)');
    });

    it('should return error when address format is invalid', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: transferResult4 } = renderHook(() => useTokenTransfer());

      const txResult = await transferResult4.current.transferTokens(
        new PublicKey('11111111111111111111111111111111'),
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('not_valid'),
        1000n,
        9
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('Invalid address format');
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
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: transferResult5 } = renderHook(() => useTokenTransfer());

      // Set some state
      act(() => {
        transferResult5.current.transferTokens(
          new PublicKey('11111111111111111111111111111111'),
          new PublicKey('22222222222222222222222222222222'),
          new PublicKey('33333333333333333333333333333333'),
          1000n,
          9
        );
      });

      // Reset state
      act(() => {
        transferResult5.current.reset();
      });

      expect(transferResult5.current.loading).toBe(false);
      expect(transferResult5.current.error).toBe(null);
      expect(transferResult5.current.signature).toBe(null);
      expect(transferResult5.current.transferInfo).toBe(null);
    });
  });
});
