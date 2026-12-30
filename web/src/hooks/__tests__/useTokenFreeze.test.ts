/**
 * Tests para useTokenFreeze hook
 */

import { describe, it, expect, vi } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useTokenFreeze } from '../useTokenFreeze';
import { PublicKey } from '@solana/web3.js';

// Mock dependencies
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
  describe('State Management', () => {
    it('should reset state correctly', () => {
      const { result } = renderHook(() => useTokenFreeze());

      // Reset state
      result.current.reset();

      expect(result.current.loading).toBe(false);
      expect(result.current.error).toBe(null);
      expect(result.current.signature).toBe(null);
      expect(result.current.freezeInfo).toBe(null);
    });
  });
});
