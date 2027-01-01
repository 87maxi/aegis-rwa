/**
 * Tests para useTokenCreate hook
 * 
 * Valida:
 * - Validaciones de inputs
 * - PDA derivation
 * - Estado del hook
 * - Error handling
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useTokenCreate } from '../useTokenCreate';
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
    localnet: {
      tokenManager: 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike',
    },
    devnet: {
      tokenManager: 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike',
    },
    mainnet: {
      tokenManager: 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike',
    },
  },
  getConnection: vi.fn(),
}));

describe('useTokenCreate', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('Input Validation', () => {
    it('should return error when wallet not connected', async () => {
      const { result: createResult } = renderHook(() => useTokenCreate());

      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;
      if (!programIdStr) {
        throw new Error('Program ID not configured');
      }

      const txResult = await createResult.current.createToken(
        'Test Token',
        'TST',
        9,
        1000000n,
        'https://metadata.example.com'
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('Wallet not connected');
    });

    it('should return error when token name is empty', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: createResult } = renderHook(() => useTokenCreate());

      const txResult = await createResult.current.createToken(
        '', // Empty name
        'TST',
        9,
        1000000n,
        'https://metadata.example.com'
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('Token name is required');
    });

    it('should return error when symbol is empty', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: createResult2 } = renderHook(() => useTokenCreate());

      const txResult = await createResult2.current.createToken(
        'Test Token',
        '', // Empty symbol
        9,
        1000000n,
        'https://metadata.example.com'
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('Token symbol is required');
    });

    it('should return error when decimals are invalid', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: createResult3 } = renderHook(() => useTokenCreate());

      // Test decimals < 0
      const txResult1 = await createResult3.current.createToken(
        'Test Token',
        'TST',
        -1,
        1000000n,
        'https://metadata.example.com'
      );
      expect(txResult1.success).toBe(false);
      expect(txResult1.error).toBe('Decimals must be between 0 and 9');

      // Test decimals > 9
      const txResult2 = await createResult3.current.createToken(
        'Test Token',
        'TST',
        10,
        1000000n,
        'https://metadata.example.com'
      );
      expect(txResult2.success).toBe(false);
      expect(txResult2.error).toBe('Decimals must be between 0 and 9');
    });

    it('should return error when supply is not positive', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: createResult4 } = renderHook(() => useTokenCreate());

      const txResult = await createResult4.current.createToken(
        'Test Token',
        'TST',
        9,
        0n, // Zero supply
        'https://metadata.example.com'
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('Initial supply must be positive');
    });

    it('should return error when metadata URI is empty', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result: createResult5 } = renderHook(() => useTokenCreate());

      const txResult = await createResult5.current.createToken(
        'Test Token',
        'TST',
        9,
        1000000n,
        '' // Empty metadata URI
      );

      expect(txResult.success).toBe(false);
      expect(txResult.error).toBe('Metadata URI is required');
    });
  });

  describe('PDA Derivation', () => {
    // Note: These tests require PDA derivation methods to be exposed on the hook
    // Currently, these methods are internal. They can be tested separately.
    it.skip('should derive token state PDA correctly', () => {
      // TODO: Add PDA derivation methods to hook return value
      // const { result } = renderHook(() => useTokenCreate());
      // const mockPublicKey = new PublicKey('11111111111111111111111111111111');
      // const mockProgramId = new PublicKey('CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike');
      // const pda = result.current.deriveTokenStatePda(mockPublicKey, mockProgramId);
      // expect(pda).toBeDefined();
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

      const { result: createResult7 } = renderHook(() => useTokenCreate());

      // Set some state
      act(() => {
        createResult7.current.createToken('Test', 'TST', 9, 1000000n, 'https://test.com');
      });

      // Reset state
      act(() => {
        createResult7.current.reset();
      });

      expect(createResult7.current.loading).toBe(false);
      expect(createResult7.current.error).toBe(null);
      expect(createResult7.current.signature).toBe(null);
      expect(createResult7.current.tokenInfo).toBe(null);
    });
  });

  describe('Validation Helpers', () => {
    it.skip('should validate Solana address correctly', () => {
      // TODO: Add isValidSolanaAddress method to hook return value
      // const { result } = renderHook(() => useTokenCreate());
      // const validAddress = new PublicKey('11111111111111111111111111111111').toString();
      // const invalidAddress = 'not_a_valid_address';
      // expect(result.current.isValidSolanaAddress(validAddress)).toBe(true);
      // expect(result.current.isValidSolanaAddress(invalidAddress)).toBe(false);
    });
  });
});
