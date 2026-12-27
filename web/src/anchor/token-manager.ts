/**
 * Anchor Client for Token Manager Program
 * 
 * Fase 4 — Migration from Legacy Solana RWA
 * Reemplaza: programs/solana-rwa (legacy, custom logic)
 * Implementa: SPL Token-2022 native implementation
 */

'use client';

import { PublicKey, Signer, Transaction, TransactionInstruction } from '@solana/web3.js';
import { Program, AnchorProvider } from '@coral-xyz/anchor';
import { PROGRAM_IDS } from '@/config/solana';

/**
 * Token Manager Program ID - extracted from config (single source of truth)
 */
export const TOKEN_MANAGER_PROGRAM_ID = PROGRAM_IDS.localnet.tokenManager;

/**
 * Initialize Token Manager Program instance
 */
export async function getTokenManagerProgram(
  provider: AnchorProvider
): Promise<Program<any>> {
  return await Program.at(TOKEN_MANAGER_PROGRAM_ID, provider) as Program<any>;
}

/**
 * Initialize RWA Mint with SPL Token-2022 TransferHook feature
 */
export async function initializeRwaMint(
  program: Program<any>,
  decimals: number,
  mintAuthority: Signer,
  freezeAuthority: Signer
): Promise<Transaction> {
  const tx = await program.methods
    .initializeRwaMint(decimals)
    .transaction();
  
  tx.recentBlockhash = (await program.provider.connection.getLatestBlockhash()).blockhash;
  tx.feePayer = mintAuthority.publicKey;
  
  return tx;
}

/**
 * Mint tokens to a destination account
 */
export async function mintTokens(
  program: Program<any>,
  mint: PublicKey,
  destination: PublicKey,
  amount: bigint,
  mintAuthority: Signer
): Promise<Transaction> {
  const tx = await program.methods
    .mintTokens(mint.toString(), destination.toString(), amount.toString())
    .transaction();
  
  tx.recentBlockhash = (await program.provider.connection.getLatestBlockhash()).blockhash;
  tx.feePayer = mintAuthority.publicKey;
  
  return tx;
}

/**
 * Burn tokens from a source account
 */
export async function burnTokens(
  program: Program<any>,
  mint: PublicKey,
  source: PublicKey,
  amount: bigint,
  owner: Signer
): Promise<Transaction> {
  const tx = await program.methods
    .burnTokens(mint.toString(), source.toString(), amount.toString())
    .transaction();
  
  tx.recentBlockhash = (await program.provider.connection.getLatestBlockhash()).blockhash;
  tx.feePayer = owner.publicKey;
  
  return tx;
}

/**
 * Freeze a token account
 */
export async function freezeAccount(
  program: Program<any>,
  account: PublicKey,
  freezeAuthority: Signer
): Promise<Transaction> {
  const tx = await program.methods
    .freezeAccount(account.toString())
    .transaction();
  
  tx.recentBlockhash = (await program.provider.connection.getLatestBlockhash()).blockhash;
  tx.feePayer = freezeAuthority.publicKey;
  
  return tx;
}

/**
 * Unfreeze (thaw) a frozen token account
 */
export async function unfreezeAccount(
  program: Program<any>,
  account: PublicKey,
  freezeAuthority: Signer
): Promise<Transaction> {
  const tx = await program.methods
    .unfreezeAccount(account.toString())
    .transaction();

  const blockhash = await program.provider.connection.getLatestBlockhash();
  tx.recentBlockhash = blockhash.blockhash;
  tx.feePayer = freezeAuthority.publicKey;
  
  return tx;
}
