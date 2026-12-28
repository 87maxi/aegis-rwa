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
 * Program IDs from Anchor.toml / declare_id!() (source of truth).
 * Used as fallback when environment variables are not set.
 * @see solana-rwa/Anchor.toml [programs.localnet]
 *
 * ⚠️ IMPORTANT: These IDs are FIXED after initial deployment.
 * - They will NOT change between builds (only new deployments change them)
 * - Always use these same IDs in .env.local for consistency
 * - Do NOT run 'anchor deploy' unless you want new IDs
 *
 * Active Programs (Refactored):
 * - tokenManager: SPL Token-2022 native implementation
 * - identityVerifier: Zero-PII Merkle proof verification
 * - complianceHookRefactor: Secure compliance with account constraints
 * - complianceAggregator: Compliance module aggregator
 * - complianceOracle: Oracle for OFAC and Sanctions
 * - credentialIssuer: Credential issuance program
 * - pythMock: Mock Pyth Price Feed for Localnet
 * - reserveOracle: Multi-sig Reserve Proof Oracle
 */
const DEFAULT_PROGRAM_IDS = {
  // Active Programs (Refactored)
  tokenManager: 'CYkr8Z7RdrJPT7FueEtFAr4doeFv1snSD4yTUGmxnike',
  identityVerifier: '95g7xXp68ZC5bH4PBLyfTwP5HxjanuTYYEX17mgv8ywc',
  complianceHookRefactor: 'Byv22Re72u5XoruZkCicbPtSuBxryuBuvR7GzFLpTyb1',
  complianceAggregator: 'FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD',
  complianceOracle: '2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa',
  credentialIssuer: '51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw',
  pythMock: '5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU',
  reserveOracle: '66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc',
} as const;

/**
 * Program IDs configuration with environment variable override.
 * Priority: env vars > DEFAULT_PROGRAM_IDS from Anchor.toml.
 * Env var names use the _LOCALNET_ / _DEVNET_ / _MAINNET_ suffix to match .env files.
 */
export const PROGRAM_IDS = {
  localnet: {
    tokenManager: process.env.NEXT_PUBLIC_TOKEN_MANAGER_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.tokenManager,
    identityVerifier: process.env.NEXT_PUBLIC_IDENTITY_VERIFIER_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityVerifier,
    complianceHookRefactor: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_REFACTOR_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHookRefactor,
    complianceAggregator: process.env.NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceAggregator,
    complianceOracle: process.env.NEXT_PUBLIC_COMPLIANCE_ORACLE_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceOracle,
    credentialIssuer: process.env.NEXT_PUBLIC_CREDENTIAL_ISSUER_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.credentialIssuer,
    pythMock: process.env.NEXT_PUBLIC_PYTH_MOCK_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.pythMock,
    reserveOracle: process.env.NEXT_PUBLIC_RESERVE_ORACLE_LOCALNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.reserveOracle,
  },
  devnet: {
    tokenManager: process.env.NEXT_PUBLIC_TOKEN_MANAGER_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.tokenManager,
    identityVerifier: process.env.NEXT_PUBLIC_IDENTITY_VERIFIER_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityVerifier,
    complianceHookRefactor: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_REFACTOR_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHookRefactor,
    complianceAggregator: process.env.NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceAggregator,
    complianceOracle: process.env.NEXT_PUBLIC_COMPLIANCE_ORACLE_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceOracle,
    credentialIssuer: process.env.NEXT_PUBLIC_CREDENTIAL_ISSUER_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.credentialIssuer,
    pythMock: process.env.NEXT_PUBLIC_PYTH_MOCK_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.pythMock,
    reserveOracle: process.env.NEXT_PUBLIC_RESERVE_ORACLE_DEVNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.reserveOracle,
  },
  mainnet: {
    tokenManager: process.env.NEXT_PUBLIC_TOKEN_MANAGER_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.tokenManager,
    identityVerifier: process.env.NEXT_PUBLIC_IDENTITY_VERIFIER_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.identityVerifier,
    complianceHookRefactor: process.env.NEXT_PUBLIC_COMPLIANCE_HOOK_REFACTOR_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceHookRefactor,
    complianceAggregator: process.env.NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceAggregator,
    complianceOracle: process.env.NEXT_PUBLIC_COMPLIANCE_ORACLE_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.complianceOracle,
    credentialIssuer: process.env.NEXT_PUBLIC_CREDENTIAL_ISSUER_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.credentialIssuer,
    pythMock: process.env.NEXT_PUBLIC_PYTH_MOCK_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.pythMock,
    reserveOracle: process.env.NEXT_PUBLIC_RESERVE_ORACLE_MAINNET_PROGRAM_ID || DEFAULT_PROGRAM_IDS.reserveOracle,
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
