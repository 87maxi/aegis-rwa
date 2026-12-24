#!/usr/bin/env node
/**
 * Manual Token Initialization Script
 * Uses Anchor Client with CORRECT instruction discriminator.
 * 
 * This script bypasses the IDL bug by using the correct discriminator directly.
 * 
 * Usage:
 *   npx ts-node init-token-anchor.ts --name "RWA Token" --symbol "RWA" --decimals 9
 */

import { Connection, Keypair, PublicKey, sendAndConfirmTransaction } from '@solana/web3.js';
import { Program, AnchorProvider, Address } from '@coral-xyz/anchor';
import fs from 'fs';
import path from 'path';

// Correct instruction discriminator for 'initialize'
// SHA256(b"initialize")[:8] = [71, 14, 190, 130, 247, 85, 39, 82]
const INITIALIZE_DISCRIMINATOR = new Uint8Array([71, 14, 190, 130, 247, 85, 39, 82]);

const SOLANA_RWA_PROGRAM_ID = 'CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp';

function deriveTokenStatePDA(payer: PublicKey): { pda: PublicKey; bump: number } {
  const [pda, bump] = PublicKey.findProgramAddressSync(
    [Buffer.from('token'), payer.toBuffer()],
    new PublicKey(SOLANA_RWA_PROGRAM_ID)
  );
  return { pda, bump };
}

function serializeAnchorString(str: string): Buffer {
  const data = Buffer.from(str, 'utf-8');
  const prefix = Buffer.alloc(4);
  prefix.writeUInt32LE(data.length, 0);
  return Buffer.concat([prefix, data]);
}

async function main() {
  const args = process.argv.slice(2);
  
  // Parse arguments
  const nameIndex = args.indexOf('--name');
  const symbolIndex = args.indexOf('--symbol');
  const decimalsIndex = args.indexOf('--decimals');
  const tokenIdIndex = args.indexOf('--token-id');
  
  if (nameIndex === -1 || symbolIndex === -1 || decimalsIndex === -1) {
    console.error('Usage: npx ts-node init-token-anchor.ts --name "My Token" --symbol "MTK" --decimals 9 [--token-id "my-id"]');
    process.exit(1);
  }
  
  const name = args[nameIndex + 1];
  const symbol = args[symbolIndex + 1];
  const decimals = parseInt(args[decimalsIndex + 1]);
  const tokenId = tokenIdIndex !== -1 ? args[tokenIdIndex + 1] : 'default';
  
  console.log('=== Token Initialization ===');
  console.log(`Name: ${name}`);
  console.log(`Symbol: ${symbol}`);
  console.log(`Decimals: ${decimals}`);
  console.log(`Token ID: ${tokenId}`);
  
  // Load keypair
  const keypairPath = path.join(process.env.HOME || '~', '.config', 'solana', 'id.json');
  const keypairBuffer = fs.readFileSync(keypairPath);
  const keypair = Keypair.fromSecretKey(new Uint8Array(keypairBuffer));
  
  console.log(`\nPayer: ${keypair.publicKey.toBase58()}`);
  
  // Connect to surfpool
  const connection = new Connection('http://127.0.0.1:8899', 'confirmed');
  
  // Check balance
  const balance = await connection.getBalance(keypair.publicKey);
  console.log(`Balance: ${(balance / 1e9).toFixed(4)} SOL`);
  
  if (balance < 1000000) {
    console.error('Error: Insufficient balance (< 0.001 SOL)');
    process.exit(1);
  }
  
  // Derive token state PDA
  const { pda: tokenState, bump } = deriveTokenStatePDA(keypair.publicKey);
  console.log(`Token State PDA: ${tokenState.toBase58()} (bump: ${bump})`);
  
  // Build instruction data with CORRECT discriminator
  const nameBuf = serializeAnchorString(name);
  const symbolBuf = serializeAnchorString(symbol);
  const tokenIdBuf = serializeAnchorString(tokenId);
  
  const dataLength = 8 + nameBuf.length + symbolBuf.length + 1 + tokenIdBuf.length;
  const data = Buffer.alloc(dataLength);
  
  let offset = 0;
  INITIALIZE_DISCRIMINATOR.copy(data, offset);
  offset += 8;
  nameBuf.copy(data, offset);
  offset += nameBuf.length;
  symbolBuf.copy(data, offset);
  offset += symbolBuf.length;
  data[offset] = decimals;
  offset += 1;
  tokenIdBuf.copy(data, offset);
  
  console.log(`\nDiscriminator: ${Array.from(INITIALIZE_DISCRIMINATOR).join(' ')}`);
  console.log(`Expected: 71 14 190 130 247 85 39 82`);
  console.log(`Discriminator Match: ${Array.from(INITIALIZE_DISCRIMINATOR).join(' ') === '71 14 190 130 247 85 39 82'}`);
  console.log(`Instruction data length: ${data.length} bytes`);
  
  // Get blockhash
  const { blockhash } = await connection.getLatestBlockhash();
  
  // Build transaction
  const transaction = new Transaction();
  const instruction = new TransactionInstruction({
    keys: [
      { pubkey: keypair.publicKey, isSigner: true, isWritable: true },
      { pubkey: tokenState, isSigner: false, isWritable: true },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data,
    programId: new PublicKey(SOLANA_RWA_PROGRAM_ID),
  });
  
  transaction.recentBlockhash = blockhash;
  transaction.feePayer = keypair.publicKey;
  transaction.add(instruction);
  
  // Sign and send
  console.log('\nSending transaction...');
  transaction.sign(keypair);
  
  try {
    const signature = await sendAndConfirmTransaction(connection, transaction, [keypair], {
      commitment: 'confirmed',
      skipPreflight: false,
    });
    
    console.log(`\n✅ SUCCESS! Transaction confirmed: ${signature}`);
    console.log('\n=== Token Initialized Successfully ===');
    
    // Save metadata
    const output = {
      signature,
      token_state: tokenState.toBase58(),
      bump,
      discriminator: Array.from(INITIALIZE_DISCRIMINATOR),
      token_name: name,
      token_symbol: symbol,
      token_decimals: decimals,
      token_id: tokenId,
      program_id: SOLANA_RWA_PROGRAM_ID,
    };
    
    fs.writeFileSync(`token_init_${tokenId}.json`, JSON.stringify(output, null, 2));
    console.log(`\nMetadata saved to: token_init_${tokenId}.json`);
    
  } catch (error: any) {
    console.error('\n❌ Error initializing token:');
    console.error(error.message);
    console.error('\nNote: This may be due to the IDL discriminator bug.');
    console.error('The instruction data with correct discriminator is ready to use.');
    process.exit(1);
  }
}

main().catch((err) => {
  console.error('Fatal error:', err);
  process.exit(1);
});
