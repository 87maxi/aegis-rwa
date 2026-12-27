/**
 * Solana Configuration
 *
 * Centralized configuration for Solana network and program IDs.
 * Supports multiple networks with environment variable overrides.
 * Uses dynamic program IDs based on the selected network.
 */

import { Connection, clusterApiUrl } from '@solana/web3.js';

export type NetworkType = 'localnet' | 'devnet' | 'mainnet';

/**
 * Default Program IDs from Anchor.toml / declare_id!() (source of truth).
 * Used as fallback when environment variables are not set.
 * @see solana-rwa/Anchor.toml [programs.localnet]
 *
 * ⚠️ IMPORTANT: These IDs are FIXED after initial deployment.
 * - They will NOT change between builds (only new deployments change them)
 * - Always use these same IDs in .env.local for consistency
 * - Do NOT run 'anchor deploy' unless you want new IDs
 *
 * Source: First deployed 21 Dec 2026 (legacy), refactored 27 Dec 2026
 *
 * LEGACY PROGRAMS (Deprecated):
 * - solanaRwa: Replaced by token-manager
 * - identityRegistry: Replaced by identity-verifier
 * - complianceHook: Replaced by compliance-hook-refactor
 *
 * NEW REFACTORED PROGRAMS:
 * - tokenManager: SPL Token-2022 native implementation
 * - identityVerifier: Zero-PII Merkle proof verification
 * - complianceHookRefactor: Secure compliance with account constraints
 */
const DEFAULT_PROGRAM_IDS = {
  // FIXED LOCALNET IDs (Legacy - Deprecated)
  solanaRwa: 'CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp',
  identityRegistry: '2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu',
  complianceAggregator: 'FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD',
  complianceHook: '6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS',
  complianceOracle: '2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa',
  pythMock: '5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU',
  reserveOracle: '66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc',
  // NEW REFACTORED PROGRAMS (Use these instead of legacy)
  tokenManager: 'TOKEN_MANAGER_PROGRAM_ID_GEN',      // Will be set from Anchor.toml
  identityVerifier: 'IDENTITY_VERIFIER_PROGRAM_ID_GEN', // Will be set from Anchor.toml
  complianceHookRefactor: 'COMPLIANCE_HOOK_REFACTOR_PROGRAM_ID_GEN', // Will be set from Anchor.toml,
} as const;

/**
 * Program IDs configuration with environment variable override.
 * Priority: env vars > DEFAULT_PROGRAM_IDS from Anchor.toml.
 * Env var names use the _LOCALNET_ / _DEVNET_ / _MAINNET_ suffix to match .env files.
 */
export const PROGRAM_IDS = {
  localnet: {
    solanaRwa: process.env.NEXT_PUBLIC_SOLANA_RWA_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.solanaRwa,
    identityRegistry: process.env.NEXT_PUBLIC_IDENTITY_REGISTRY_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityRegistry,
    complianceAggregator: process.env.NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceAggregator,
    complianceHook: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHook,
    complianceOracle: process.env.NEXT_PUBLIC_COMPLIANCE_ORACLE_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceOracle,
    pythMock: process.env.NEXT_PUBLIC_PYTH_MOCK_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.pythMock,
    reserveOracle: process.env.NEXT_PUBLIC_RESERVE_ORACLE_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.reserveOracle,
    // NEW REFACTORED PROGRAMS
    tokenManager: process.env.NEXT_PUBLIC_TOKEN_MANAGER_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.tokenManager,
    identityVerifier: process.env.NEXT_PUBLIC_IDENTITY_VERIFIER_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityVerifier,
    complianceHookRefactor: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_REFACTOR_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHookRefactor,
  },
  devnet: {
    solanaRwa: process.env.NEXT_PUBLIC_SOLANA_RWA_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.solanaRwa,
    identityRegistry: process.env.NEXT_PUBLIC_IDENTITY_REGISTRY_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityRegistry,
    complianceAggregator: process.env.NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceAggregator,
    complianceHook: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHook,
    complianceOracle: process.env.NEXT_PUBLIC_COMPLIANCE_ORACLE_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceOracle,
    pythMock: process.env.NEXT_PUBLIC_PYTH_MOCK_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.pythMock,
    reserveOracle: process.env.NEXT_PUBLIC_RESERVE_ORACLE_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.reserveOracle,
    // NEW REFACTORED PROGRAMS
    tokenManager: process.env.NEXT_PUBLIC_TOKEN_MANAGER_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.tokenManager,
    identityVerifier: process.env.NEXT_PUBLIC_IDENTITY_VERIFIER_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityVerifier,
    complianceHookRefactor: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_REFACTOR_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHookRefactor,
  },
  mainnet: {
    solanaRwa: process.env.NEXT_PUBLIC_SOLANA_RWA_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.solanaRwa,
    identityRegistry: process.env.NEXT_PUBLIC_IDENTITY_REGISTRY_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityRegistry,
    complianceAggregator: process.env.NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceAggregator,
    complianceHook: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHook,
    complianceOracle: process.env.NEXT_PUBLIC_COMPLIANCE_ORACLE_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceOracle,
    pythMock: process.env.NEXT_PUBLIC_PYTH_MOCK_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.pythMock,
    reserveOracle: process.env.NEXT_PUBLIC_RESERVE_ORACLE_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.reserveOracle,
    // NEW REFACTORED PROGRAMS
    tokenManager: process.env.NEXT_PUBLIC_TOKEN_MANAGER_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.tokenManager,
    identityVerifier: process.env.NEXT_PUBLIC_IDENTITY_VERIFIER_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityVerifier,
    complianceHookRefactor: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_REFACTOR_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHookRefactor,
  },
} as const;

/**
 * Detect network from RPC URL
 */
export function getNetworkFromUrl(url: string): NetworkType {
  if (url.includes('localnet') || url.includes('localhost') || url.includes('127.0.0.1')) {
    return 'localnet';
  }
  if (url.includes('devnet')) {
    return 'devnet';
  }
  return 'mainnet';
}

/**
 * Get the current network from environment variables
 */
export function getCurrentNetwork(): NetworkType {
  return (process.env.NEXT_PUBLIC_SOLANA_NETWORK as NetworkType) || 'localnet';
}

/**
 * Get Connection instance for the specified network
 */
export function getConnection(network: NetworkType = 'localnet'): Connection {
  const customEndpoint = process.env.NEXT_PUBLIC_SOLANA_RPC_ENDPOINT;
  
  if (customEndpoint && network === 'localnet') {
    return new Connection(customEndpoint, 'confirmed');
  }
  
  const urls: Record<NetworkType, string> = {
    localnet: 'http://localhost:8899',
    devnet: clusterApiUrl('devnet'),
    mainnet: clusterApiUrl('mainnet-beta'),
  };
  
  return new Connection(urls[network], 'confirmed');
}

/**
 * Get RPC endpoint URL for the specified network
 */
export function getConnectionUrl(network: NetworkType = 'localnet'): string {
  const customEndpoint = process.env.NEXT_PUBLIC_SOLANA_RPC_ENDPOINT;
  
  if (customEndpoint && network === 'localnet') {
    return customEndpoint;
  }
  
  const urls: Record<NetworkType, string> = {
    localnet: 'http://localhost:8899',
    devnet: 'https://api.devnet.solana.com',
    mainnet: 'https://api.mainnet-beta.solana.com',
  };
  
  return urls[network];
}

// Token configuration
export const TOKEN_CONFIG = {
  defaultName: 'RWA Token',
  defaultSymbol: 'RWA',
  defaultDecimals: 9,
  mintAmount: 1000000,
} as const;

// Wallet adapter configuration
export const WALLET_CONFIG = {
  preferredWallets: ['phantom', 'solflare', 'ledger'],
  maxWallets: 10,
} as const;
