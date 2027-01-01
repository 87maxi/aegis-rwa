/**
 * Test Setup File
 * 
 * Configura el entorno de pruebas para React y WalletAdapter
 */

import '@testing-library/jest-dom';
import { beforeAll, afterAll } from 'vitest';

// Mock de window.solana para wallet adapter
const mockSolanaProvider = {
  connect: vi.fn().mockResolvedValue({ publicKey: null }),
  disconnect: vi.fn().mockResolvedValue(),
  on: vi.fn(),
  removeListener: vi.fn(),
};

beforeAll(() => {
  // Set up mock wallet
  Object.defineProperty(global.window, 'solana', {
    value: mockSolanaProvider,
    writable: true,
    configurable: true,
  });

  // Mock Connection
  vi.mock('@solana/web3.js', async (importOriginal) => {
    const actual = await importOriginal();
    return {
      ...actual,
      Connection: vi.fn().mockImplementation(() => ({
        getLatestBlockhash: vi.fn().mockResolvedValue({
          blockhash: '11111111111111111111111111111111',
          lastValidBlockHeight: 1000000,
        }),
        getMinimumBalanceForRentExemption: vi.fn().mockResolvedValue(1000000),
        requestAirdrop: vi.fn().mockResolvedValue('11111111111111111111111111111111'),
        confirmTransaction: vi.fn().mockResolvedValue({ sig: 'confirmed' }),
        getAccountInfo: vi.fn().mockResolvedValue(null),
        getParsedAccountInfo: vi.fn().mockResolvedValue({
          value: {
            data: ['mint', { parsed: { info: { supply: '1000000', decimals: 9 } } }],
          },
        }),
        getTokenAccountBalance: vi.fn().mockResolvedValue({
          value: { decimals: 9, amount: '1000000' },
        }),
      })),
    };
  });
});

afterAll(() => {
  // Cleanup
  delete (global.window as any).solana;
});
