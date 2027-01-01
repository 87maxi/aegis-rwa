/**
 * Integration Test Suite - Frontend Hooks
 * 
 * Tests for frontend hook integration and validation
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useTokenCreate } from '../useTokenCreate';
import { useTokenTransfer } from '../useTokenTransfer';
import { useTokenFreeze } from '../useTokenFreeze';
import { PublicKey } from '@solana/web3.js';

// Mock dependencies
vi.mock('@solana/wallet-adapter-react', () => ({
  useConnection: vi.fn(() => ({
    connection: {
      getLatestBlockhash: vi.fn().mockResolvedValue({
        blockhash: '11111111111111111111111111111111',
        lastValidBlockHeight: 1000000,
      }),
      getAccountInfo: vi.fn().mockResolvedValue(null),
    },
  })),
  useWallet: vi.fn(() => ({
    publicKey: null,
    sendTransaction: vi.fn().mockResolvedValue('signature'),
  })),
}));

describe('Integration Tests - Hooks Validation', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('useTokenCreate Integration', () => {
    it('should validate all input parameters', async () => {
      const mockConnection = {
        getLatestBlockhash: vi.fn().mockResolvedValue({
          blockhash: '11111111111111111111111111111111',
          lastValidBlockHeight: 1000000,
        }),
      };
      
      const mockWallet = {
        publicKey: null,
        sendTransaction: vi.fn(),
      };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result } = renderHook(() => useTokenCreate());

      // Test empty inputs
      const emptyName = await result.current.createToken(
        '', 'TST', 9, 1000000n, 'https://test.com'
      );
      expect(emptyName.success).toBe(false);
      expect(emptyName.error).toBe('Token name is required');

      const emptySymbol = await result.current.createToken(
        'Test', '', 9, 1000000n, 'https://test.com'
      );
      expect(emptySymbol.success).toBe(false);
      expect(emptySymbol.error).toBe('Token symbol is required');

      const invalidDecimals = await result.current.createToken(
        'Test', 'TST', 10, 1000000n, 'https://test.com'
      );
      expect(invalidDecimals.success).toBe(false);
      expect(invalidDecimals.error).toBe('Decimals must be between 0 and 9');

      const zeroSupply = await result.current.createToken(
        'Test', 'TST', 9, 0n, 'https://test.com'
      );
      expect(zeroSupply.success).toBe(false);
      expect(zeroSupply.error).toBe('Initial supply must be positive');

      const emptyMetadata = await result.current.createToken(
        'Test', 'TST', 9, 1000000n, ''
      );
      expect(emptyMetadata.success).toBe(false);
      expect(emptyMetadata.error).toBe('Metadata URI is required');
    });

    it('should reset state correctly', async () => {
      const { result } = renderHook(() => useTokenCreate());

      // Set some state
      await act(async () => {
        await result.current.createToken('Test', 'TST', 9, 1000000n, 'https://test.com');
      });

      // Reset
      act(() => {
        result.current.reset();
      });

      expect(result.current.loading).toBe(false);
      expect(result.current.error).toBe(null);
      expect(result.current.signature).toBe(null);
      expect(result.current.tokenInfo).toBe(null);
    });
  });

  describe('useTokenTransfer Integration', () => {
    it('should validate transfer inputs', async () => {
      const mockConnection = {
        getLatestBlockhash: vi.fn().mockResolvedValue({
          blockhash: '11111111111111111111111111111111',
          lastValidBlockHeight: 1000000,
        }),
      };
      
      const mockWallet = {
        publicKey: null,
        sendTransaction: vi.fn(),
      };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result } = renderHook(() => useTokenTransfer());

      // Test missing addresses
      const missingAddr = await result.current.transferTokens(
        null as any,
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('33333333333333333333333333333333'),
        1000n,
        9
      );
      expect(missingAddr.success).toBe(false);
      expect(missingAddr.error).toBe('All addresses are required');

      // Test zero amount
      const zeroAmount = await result.current.transferTokens(
        new PublicKey('11111111111111111111111111111111'),
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('33333333333333333333333333333333'),
        0n,
        9
      );
      expect(zeroAmount.success).toBe(false);
      expect(zeroAmount.error).toBe('Amount must be positive');

      // Test invalid decimals
      const invalidDecimals = await result.current.transferTokens(
        new PublicKey('11111111111111111111111111111111'),
        new PublicKey('22222222222222222222222222222222'),
        new PublicKey('33333333333333333333333333333333'),
        1000n,
        10
      );
      expect(invalidDecimals.success).toBe(false);
      expect(invalidDecimals.error).toBe('Invalid decimals (0-9)');
    });

    it('should reset state correctly', async () => {
      const { result } = renderHook(() => useTokenTransfer());

      await act(async () => {
        await result.current.transferTokens(
          new PublicKey('11111111111111111111111111111111'),
          new PublicKey('22222222222222222222222222222222'),
          new PublicKey('33333333333333333333333333333333'),
          1000n,
          9
        );
      });

      act(() => {
        result.current.reset();
      });

      expect(result.current.loading).toBe(false);
      expect(result.current.error).toBe(null);
      expect(result.current.transferInfo).toBe(null);
    });
  });

  describe('useTokenFreeze Integration', () => {
    it('should validate freeze inputs', async () => {
      const mockConnection = {
        getLatestBlockhash: vi.fn().mockResolvedValue({
          blockhash: '11111111111111111111111111111111',
          lastValidBlockHeight: 1000000,
        }),
        getAccountInfo: vi.fn().mockResolvedValue({
          data: Buffer.from([0]),
        }),
      };
      
      const mockWallet = {
        publicKey: null,
        sendTransaction: vi.fn(),
      };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result } = renderHook(() => useTokenFreeze());

      // Test missing addresses
      const missingAddr = await result.current.freezeAccount(
        null as any,
        new PublicKey('22222222222222222222222222222222')
      );
      expect(missingAddr.success).toBe(false);
      expect(missingAddr.error).toBe('All addresses are required');
    });

    it('should reset state correctly', async () => {
      const { result } = renderHook(() => useTokenFreeze());

      await act(async () => {
        await result.current.freezeAccount(
          new PublicKey('11111111111111111111111111111111'),
          new PublicKey('22222222222222222222222222222222')
        );
      });

      act(() => {
        result.current.reset();
      });

      expect(result.current.loading).toBe(false);
      expect(result.current.error).toBe(null);
      expect(result.current.freezeInfo).toBe(null);
    });
  });
});
