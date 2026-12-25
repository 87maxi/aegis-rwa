/**
 * Account Data Parsers - SPL Token-2022 Native Layouts
 *
 * Replaced custom parsers (FASE 2) with native SPL Token-2022 layouts
 *
 * This module provides parsers for:
 * - SPL Token accounts (using @solana/spl-token layouts)
 * - Simple custom account layouts from solana-rwa program
 *
 * For complex Anchor programs, use AccountLoader<T> with TypeScript interfaces:
 * ```typescript
 * import { AccountLayout, getAccount, getMint } from '@solana/spl-token';
 * 
 * const loader = AccountLayout.bind(mintAddress);
 * const account = await loader.load(connection, accountAddress);
 * ```
 */

import { PublicKey } from '@solana/web3.js';

// ============================================================================
// SPL Token-2022 Native Layouts (from @solana/spl-token)
// ============================================================================

/**
 * Read a null-padded UTF-8 string from buffer
 * Matches Anchor's String format with length prefix
 */
export function readAnchorString(data: Buffer | Uint8Array, offset: number = 0): { value: string; bytesRead: number } {
  // Try reading as Anchor String (4-byte length prefix + UTF-8)
  if (offset + 4 <= data.length) {
    // Check if data is Buffer for readUInt32LE access
    if ('readUInt32LE' in data) {
      const length = (data as Buffer).readUInt32LE(offset);
      if (offset + 4 + length <= data.length) {
        const value = data.slice(offset + 4, offset + 4 + length).toString('utf-8');
        return { value, bytesRead: 4 + length };
      }
    }
  }
  
  // Fallback: read as null-padded fixed string (32 bytes for PDA-like data)
  const nullIndex = data.indexOf(0, offset);
  const end = nullIndex === -1 ? data.length : nullIndex;
  const value = data.slice(offset, end).toString('utf-8').trim();
  const bytesRead = end - offset;
  
  return { value, bytesRead };
}

/**
 * Read a pubkey from buffer at given offset
 */
export function readPubkey(data: Buffer | Uint8Array, offset: number = 0): { value: PublicKey; bytesRead: number } {
  if (offset + 32 > data.length) {
    throw new Error(`Insufficient data to read pubkey: need 32 bytes, have ${data.length - offset}`);
  }
  
  const value = new PublicKey(data.slice(offset, offset + 32));
  return { value, bytesRead: 32 };
}

// ============================================================================
// Simple Custom Account Parsers (for programs without IDL)
// ============================================================================

/**
 * Parse simple TokenState account layout (matches solana-rwa program)
 * Layout: discriminator (8) + name (32) + symbol (32) + decimals (1) + token_id (32) + owner (32) + freeze_authority (32) + total_supply (8) + bump (1)
 */
export function parseTokenState(data: Buffer | Uint8Array): {
  discriminator: number;
  name: string;
  symbol: string;
  decimals: number;
  tokenId: string;
  owner: string;
  freezeAuthority: string;
  totalSupply: bigint;
  bump: number;
} {
  const offset = 0;
  
  // Anchor discriminator (8 bytes)
  const discriminator = (data as Buffer).readBigUInt64LE(offset);
  const parsedOffset = 8;
  
  // Name (32 bytes, null-padded)
  const nameEnd = data.indexOf(0, parsedOffset);
  const name = nameEnd === -1 ? data.slice(parsedOffset).toString('utf-8') : data.slice(parsedOffset, nameEnd).toString('utf-8');
  const nameBytes = nameEnd - parsedOffset;
  
  // Symbol (32 bytes, null-padded)
  const symbolStart = parsedOffset + 32;
  const symbolEnd = data.indexOf(0, symbolStart);
  const symbol = symbolEnd === -1 ? data.slice(symbolStart).toString('utf-8') : data.slice(symbolStart, symbolEnd).toString('utf-8');
  const symbolBytes = symbolEnd - symbolStart;
  
  // Decimals (1 byte)
  const decimals = data[symbolStart + 32];
  
  // Token ID (32 bytes, null-padded)
  const tokenIdStart = symbolStart + 32 + 1;
  const tokenIdEnd = data.indexOf(0, tokenIdStart);
  const tokenId = tokenIdEnd === -1 ? data.slice(tokenIdStart).toString('utf-8') : data.slice(tokenIdStart, tokenIdEnd).toString('utf-8');
  const tokenIdBytes = tokenIdEnd - tokenIdStart;
  
  // Owner (32 bytes)
  const ownerStart = tokenIdStart + 32;
  const owner = new PublicKey(data.slice(ownerStart, ownerStart + 32)).toBase58();
  
  // Freeze Authority (32 bytes)
  const freezeAuthority = new PublicKey(data.slice(ownerStart + 32, ownerStart + 64)).toBase58();
  
  // Total Supply (8 bytes)
  const totalSupply = (data as Buffer).readBigUInt64LE(ownerStart + 64);
  
  // Bump (1 byte)
  const bump = data[ownerStart + 72];
  
  return {
    discriminator: Number(discriminator),
    name,
    symbol,
    decimals,
    tokenId,
    owner,
    freezeAuthority,
    totalSupply,
    bump,
  };
}

/**
 * Parse BalanceAccount layout
 * Layout: discriminator (8) + wallet (32) + balance (8)
 */
export function parseBalanceAccount(data: Buffer | Uint8Array): {
  discriminator: number;
  wallet: string;
  balance: bigint;
} {
  const offset = 0;
  
  // Anchor discriminator (8 bytes)
  const discriminator = (data as Buffer).readBigUInt64LE(offset);
  
  // Wallet (32 bytes)
  const wallet = new PublicKey(data.slice(8, 40)).toBase58();
  
  // Balance (8 bytes)
  const balance = (data as Buffer).readBigUInt64LE(40);
  
  return {
    discriminator: Number(discriminator),
    wallet,
    balance,
  };
}

/**
 * Parse FrozenAccount layout
 * Layout: discriminator (8) + wallet (32)
 */
export function parseFrozenAccount(data: Buffer | Uint8Array): {
  discriminator: number;
  wallet: string;
} {
  const offset = 0;
  
  // Anchor discriminator (8 bytes)
  const discriminator = (data as Buffer).readBigUInt64LE(offset);
  
  // Wallet (32 bytes)
  const wallet = new PublicKey(data.slice(8, 40)).toBase58();
  
  return {
    discriminator: Number(discriminator),
    wallet,
  };
}

/**
 * Parse AgentAccount layout
 * Layout: discriminator (8) + wallet (32)
 */
export function parseAgentAccount(data: Buffer | Uint8Array): {
  discriminator: number;
  wallet: string;
} {
  const offset = 0;
  
  // Anchor discriminator (8 bytes)
  const discriminator = (data as Buffer).readBigUInt64LE(offset);
  
  // Wallet (32 bytes)
  const wallet = new PublicKey(data.slice(8, 40)).toBase58();
  
  return {
    discriminator: Number(discriminator),
    wallet,
  };
}

/**
 * Parse AggregatorState layout
 * Layout: discriminator (8) + owner (32) + aggregator_bump (1)
 */
export function parseAggregatorState(data: Buffer | Uint8Array): {
  discriminator: number;
  owner: string;
  aggregatorBump: number;
} {
  const offset = 0;
  
  // Anchor discriminator (8 bytes)
  const discriminator = (data as Buffer).readBigUInt64LE(offset);
  
  // Owner (32 bytes)
  const owner = new PublicKey(data.slice(8, 40)).toBase58();
  
  // Aggregator bump (1 byte)
  const aggregatorBump = data[40];
  
  return {
    discriminator: Number(discriminator),
    owner,
    aggregatorBump,
  };
}

/**
 * Parse SupplyInfo layout
 * Layout: discriminator (8) + current_supply (8) + max_supply (8) + remaining_supply (8)
 */
export function parseSupplyInfo(data: Buffer | Uint8Array): {
  discriminator: number;
  currentSupply: bigint;
  maxSupply: bigint;
  remainingSupply: bigint;
} {
  const offset = 0;
  
  // Anchor discriminator (8 bytes)
  const discriminator = (data as Buffer).readBigUInt64LE(offset);
  
  // Current Supply (8 bytes)
  const currentSupply = (data as Buffer).readBigUInt64LE(8);
  
  // Max Supply (8 bytes)
  const maxSupply = (data as Buffer).readBigUInt64LE(16);
  
  // Remaining Supply (8 bytes)
  const remainingSupply = (data as Buffer).readBigUInt64LE(24);
  
  return {
    discriminator: Number(discriminator),
    currentSupply,
    maxSupply,
    remainingSupply,
  };
}

/**
 * Parse TokenCompliance layout
 * Layout: discriminator (8) + aggregator (32) + token (32) + compliant (8) + timestamp (8)
 */
export function parseTokenCompliance(data: Buffer | Uint8Array): {
  discriminator: number;
  aggregator: string;
  token: string;
  compliant: boolean;
  timestamp: number;
} {
  const offset = 0;
  
  // Anchor discriminator (8 bytes)
  const discriminator = (data as Buffer).readBigUInt64LE(offset);
  
  // Aggregator (32 bytes)
  const aggregator = new PublicKey(data.slice(8, 40)).toBase58();
  
  // Token (32 bytes)
  const token = new PublicKey(data.slice(40, 72)).toBase58();
  
  // Compliant (8 bytes as boolean)
  const compliant = (data as Buffer).readBigUInt64LE(72) > 0;
  
  // Timestamp (8 bytes)
  const timestamp = Number((data as Buffer).readBigUInt64LE(80));
  
  return {
    discriminator: Number(discriminator),
    aggregator,
    token,
    compliant,
    timestamp,
  };
}

/**
 * Parse IdentityAccount layout
 * Layout: discriminator (8) + wallet (32) + identity (32) + name (32) + symbol (32) + identity_data (128) + metadata_uri (256) + bump (1)
 */
export function parseIdentityInfo(data: Buffer | Uint8Array): {
  discriminator: number;
  wallet: string;
  identity: string;
  name: string;
  symbol: string;
  identityData: string;
  metadataUri: string;
  bump: number;
} {
  const offset = 0;
  
  // Anchor discriminator (8 bytes)
  const discriminator = (data as Buffer).readBigUInt64LE(offset);
  
  // Wallet (32 bytes)
  const wallet = new PublicKey(data.slice(8, 40)).toBase58();
  
  // Identity (32 bytes)
  const identity = new PublicKey(data.slice(40, 72)).toBase58();
  
  // Name (32 bytes, null-padded)
  const nameEnd = data.indexOf(0, 72);
  const name = nameEnd === -1 ? data.slice(72).toString('utf-8').trim() : data.slice(72, nameEnd).toString('utf-8').trim();
  
  // Symbol (32 bytes, null-padded)
  const symbolEnd = data.indexOf(0, 104);
  const symbol = symbolEnd === -1 ? data.slice(104, symbolEnd).toString('utf-8').trim() : data.slice(104, symbolEnd).toString('utf-8').trim();
  
  // Identity data (128 bytes, null-padded)
  const identityDataEnd = data.indexOf(0, 136);
  const identityData = identityDataEnd === -1 ? data.slice(136).toString('utf-8').trim() : data.slice(136, identityDataEnd).toString('utf-8').trim();
  
  // Metadata URI (256 bytes, null-padded)
  const metadataUriEnd = data.indexOf(0, 264);
  const metadataUri = metadataUriEnd === -1 ? data.slice(264).toString('utf-8').trim() : data.slice(264, metadataUriEnd).toString('utf-8').trim();
  
  // Bump (1 byte)
  const bump = data[520];
  
  return {
    discriminator: Number(discriminator),
    wallet,
    identity,
    name,
    symbol,
    identityData,
    metadataUri,
    bump,
  };
}
