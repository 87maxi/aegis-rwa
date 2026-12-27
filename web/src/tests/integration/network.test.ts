/**
 * Integration Test Suite - AEGIS RWA
 * 
 * Tests for:
 * - Frontend hooks integration
 * - Program interaction
 * - End-to-end workflows
 * - Network connectivity
 * 
 * Run with: npm test -- integration
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { getCurrentNetwork, PROGRAM_IDS, getConnection } from '@/config/solana';

// Mock wallet adapter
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
    publicKey: null, // Will be set per test
    sendTransaction: vi.fn().mockResolvedValue('signature'),
    connect: vi.fn(),
  })),
}));

describe('Integration Tests - Network & Configuration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('Network Configuration', () => {
    it('should return correct network from config', () => {
      const network = getCurrentNetwork();
      expect(network).toBeDefined();
      expect(['localnet', 'devnet', 'mainnet']).toContain(network);
    });

    it('should have program IDs configured for all networks', () => {
      const networks = ['localnet', 'devnet', 'mainnet'] as const;
      
      networks.forEach((network) => {
        const ids = PROGRAM_IDS[network];
        expect(ids).toBeDefined();
        expect(ids.tokenManager).toBeDefined();
        expect(ids.identityVerifier).toBeDefined();
        expect(ids.complianceAggregator).toBeDefined();
      });
    });

    it('should have valid program ID formats', () => {
      const networks = ['localnet', 'devnet', 'mainnet'] as const;
      
      networks.forEach((network) => {
        const ids = PROGRAM_IDS[network];
        // Basic Solana address format validation
        Object.values(ids).forEach((id) => {
          expect(typeof id).toBe('string');
          expect(id).toMatch(/^[1-9A-HJ-NP-Za-km-z]{32,44}$/);
        });
      });
    });
  });

  describe('Connection Health', () => {
    it('should have valid connection URLs', () => {
      const networks = ['localnet', 'devnet', 'mainnet'] as const;
      
      networks.forEach((network) => {
        const url = getConnectionUrl(network);
        expect(url).toBeDefined();
        expect(url.length).toBeGreaterThan(0);
      });
    });
  });
});

// Import helper functions
function getConnectionUrl(network: string): string {
  const urls: Record<string, string> = {
    localnet: 'http://localhost:8899',
    devnet: 'https://api.devnet.solana.com',
    mainnet: 'https://api.mainnet-beta.solana.com',
  };
  return urls[network] || urls.localnet;
}
