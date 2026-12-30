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
import { useTokenCreate } from '../hooks/useTokenCreate';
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
      const { result } = renderHook(() => useTokenCreate());
      
      const network = getCurrentNetwork();
      const programIdStr = PROGRAM_IDS[network]?.tokenManager;
      if (!programIdStr) {
        throw new Error('Program ID not configured');
      }

      const result = await result.current.createToken(
        'Test Token',
        'TST',
        9,
        1000000n,
        'https://metadata.example.com'
      );

      expect(result.success).toBe(false);
      expect(result.error).toBe('Wallet not connected');
    });

    it('should return error when token name is empty', async () => {
      const mockPublicKey = { toString: () => 'test' };
      const mockConnection = { getLatestBlockhash: vi.fn() };
      const mockWallet = { publicKey: mockPublicKey, sendTransaction: vi.fn() };

      vi.mocked(require('@solana/wallet-adapter-react').useConnection).mockReturnValue({
        connection: mockConnection,
      });
      vi.mocked(require('@solana/wallet-adapter-react').useWallet).mockReturnValue(mockWallet);

      const { result } = renderHook(() => useTokenCreate());

      const txResult = await result.current.createToken(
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

      const { result } = renderHook(() => useTokenCreate());

      const txResult = await result.current.createToken(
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

      const { result } = renderHook(() => useTokenCreate());

      // Test decimals < 0
      const txResult1 = await result.current.createToken(
        'Test Token',
        'TST',
        -1,
        1000000n,
        'https://metadata.example.com'
      );
      expect(txResult1.success).toBe(false);
      expect(txResult1.error).toBe('Decimals must be between 0 and 9');

      // Test decimals > 9
      const txResult2 = await result.current.createToken(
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

      const { result } = renderHook(() => useTokenCreate());

      const txResult = await result.current.createToken(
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

      const { result } = renderHook(() => useTokenCreate());

      const txResult = await result.current.createToken(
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
    it('should derive token state PDA correctly', () => {
      const { result } = renderHook(() => useTokenCreate());
      
      const mockPublicKey = new PublicKey('11111111111111111111111111111111');
      const mockProgramId = new PublicKey('CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike');
      
      const pda = result.current.deriveTokenStatePda(mockPublicKey, mockProgramId);
      
      expect(pda).toBeDefined();
      expect(typeof pda.toString()).toBe('string');
    });

    it('should derive frozen PDA correctly', () => {
      const { result } = renderHook(() => useTokenCreate());
      
      const mockPublicKey = new PublicKey('11111111111111111111111111111111');
      const mockProgramId = new PublicKey('CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike');
      const mockTokenStatePda = new PublicKey('22222222222222222222222222222222');
      
      const pda = result.current.deriveFrozenPda(mockTokenStatePda, mockPublicKey, mockProgramId);
      
      expect(pda).toBeDefined();
    });

    it('should derive mint PDA correctly', () => {
      const { result } = renderHook(() => useTokenCreate());
      
      const mockPublicKey = new PublicKey('11111111111111111111111111111111');
      const mockProgramId = new PublicKey('CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike');
      const mockTokenStatePda = new PublicKey('22222222222222222222222222222222');
      
      const pda = result.current.deriveMintPda(mockTokenStatePda, mockProgramId);
      
      expect(pda).toBeDefined();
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

      const { result } = renderHook(() => useTokenCreate());

      // Set some state
      act(() => {
        result.current.createToken('Test', 'TST', 9, 1000000n, 'https://test.com');
      });

      // Reset state
      act(() => {
        result.current.reset();
      });

      expect(result.current.loading).toBe(false);
      expect(result.current.error).toBe(null);
      expect(result.current.signature).toBe(null);
      expect(result.current.tokenInfo).toBe(null);
    });
  });

  describe('Validation Helpers', () => {
    it('should validate Solana address correctly', () => {
      const { result } = renderHook(() => useTokenCreate());
      
      const validAddress = new PublicKey('11111111111111111111111111111111').toString();
      const invalidAddress = 'not_a_valid_address';

      expect(result.current.isValidSolanaAddress(validAddress)).toBe(true);
      expect(result.current.isValidSolanaAddress(invalidAddress)).toBe(false);
    });
  });
});
