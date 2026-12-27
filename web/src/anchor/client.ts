'use client';

/**
 * Anchor SDK Client - Transaction Execution Helpers
 *
 * Fase 5 — Refactorización Frontend
 * Eliminados re-exports de clients legacy (solana-rwa, identity, compliance)
 * Mantenidas funciones de ejecución de transacciones (program-agnostic)
 *
 * Las instrucciones específicas de programa se gestionan en:
 * - @solana/spl-token (SPL Token-2022 native)
 * - token-manager program (via Anchor SDK)
 * - identity-verifier program (via Anchor SDK)
 */

// ============================================================================
// PDA derivation helpers (re-exported from pdas.ts)
// ============================================================================

export {
  deriveBalancePda,
  deriveFrozenPda,
  deriveAgentPda,
  deriveTokenStatePda,
  deriveRegistryPda,
  deriveAggregatorPda,
  deriveCompliancePda,
  getIdentityPda,
} from './pdas';

// ============================================================================
// Discriminators (single source of truth)
// ============================================================================

export {
  SOLANA_RWA_DISCRIMINATORS,
  ACCOUNT_DISCRIMINATORS,
  DISCRIMINATOR_MAP,
} from './discriminators';

// ============================================================================
// Legacy Hooks - DEPRECATED STUBS
//
// The following hooks are deprecated and have been replaced by specialized hooks:
// - useAuthorityOperations → Use @solana/spl-token native transfer
// - useTransferOperations → useTokenTransfer, useTokenMint, useTokenBurn
// - useIdentityActions → Use identity-verifier with MerkleProofForm
//
// These stubs provide clear error messages for developers.
// ============================================================================

/**
 * @deprecated Use @solana/spl-token native instructions or useTokenTransfer hook
 */
export const buildTransferInstruction = (() => {
  throw new Error(
    'buildTransferInstruction is deprecated. ' +
    'Use useTokenTransfer hook or @solana/spl-token native transfer instruction.'
  );
}) as never;

/**
 * @deprecated Use useTokenMint hook
 */
export const buildMintInstruction = (() => {
  throw new Error(
    'buildMintInstruction is deprecated. ' +
    'Use useTokenMint hook.'
  );
}) as never;

/**
 * @deprecated Use useTokenBurn hook
 */
export const buildBurnInstruction = (() => {
  throw new Error(
    'buildBurnInstruction is deprecated. ' +
    'Use useTokenBurn hook.'
  );
}) as never;

/**
 * @deprecated Use @solana/spl-token native transfer
 */
export const buildTransferOwnerInstruction = (() => {
  throw new Error(
    'buildTransferOwnerInstruction is deprecated. ' +
    'Use @solana/spl-token native instructions.'
  );
}) as never;

/**
 * @deprecated Use @solana/spl-token native freeze authority transfer
 */
export const buildTransferFreezeAuthorityInstruction = (() => {
  throw new Error(
    'buildTransferFreezeAuthorityInstruction is deprecated. ' +
    'Use @solana/spl-token native instructions.'
  );
}) as never;

// ============================================================================
// Transaction execution helpers (program-agnostic)
// ============================================================================

import {
  PublicKey,
  Transaction,
  TransactionInstruction,
  VersionedTransaction,
  TransactionMessage,
  type Connection,
} from '@solana/web3.js';
import { PROGRAM_IDS } from '@/config/solana';
import type { NetworkType } from '@/config/solana';

/**
 * Get the program ID for the current network
 */
export function getProgramId(
  network: NetworkType = 'localnet',
  program: 'tokenManager' | 'identityVerifier' | 'complianceHookRefactor' = 'tokenManager'
): PublicKey {
  const programIdStr = PROGRAM_IDS[network]?.[program];
  if (!programIdStr) {
    throw new Error(`Program ID not found for ${program} on ${network}`);
  }
  return new PublicKey(programIdStr);
}

/**
 * Execute a legacy transaction with the Solana RWA program using wallet signing.
 * 
 * @deprecated Use @solana/spl-token native instructions or Anchor SDK directly
 */
export async function executeTransaction(
  connection: Connection,
  instruction: { keys: Array<{ pubkey: PublicKey; isSigner: boolean; isWritable: boolean }>; data: Buffer },
  payer: PublicKey,
  programId: PublicKey,
  signTransaction: (transaction: Transaction) => Promise<Transaction>
): Promise<string> {
  const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash();

  const txInstruction = new TransactionInstruction({
    keys: instruction.keys,
    data: instruction.data,
    programId,
  });

  const transaction = new Transaction({
    blockhash,
    lastValidBlockHeight,
    feePayer: payer,
  }).add(txInstruction);

  const signedTransaction = await signTransaction(transaction);

  const signature = await connection.sendTransaction(signedTransaction, [], {
    skipPreflight: false,
    preflightCommitment: 'confirmed',
  });

  await connection.confirmTransaction(
    { signature, blockhash, lastValidBlockHeight },
    'confirmed'
  );

  return signature;
}

/**
 * Execute a versioned transaction with wallet signing.
 * 
 * @deprecated Use wallet adapter sendTransaction instead
 */
export async function executeVersionedTransaction(
  connection: Connection,
  instruction: { keys: Array<{ pubkey: PublicKey; isSigner: boolean; isWritable: boolean }>; data: Buffer },
  payer: PublicKey,
  programId: PublicKey,
  signTransaction: (transaction: VersionedTransaction) => Promise<VersionedTransaction>
): Promise<string> {
  const { blockhash } = await connection.getLatestBlockhash();

  const txInstruction = new TransactionInstruction({
    keys: instruction.keys,
    data: instruction.data,
    programId,
  });

  const message = new TransactionMessage({
    payerKey: payer,
    recentBlockhash: blockhash,
    instructions: [txInstruction],
  }).compileToV0Message();

  const transaction = new VersionedTransaction(message);
  const signedTransaction = await signTransaction(transaction);

  const signature = await connection.sendTransaction(signedTransaction, {
    maxRetries: 3,
    skipPreflight: false,
  });

  const { lastValidBlockHeight: lvb } = await connection.getLatestBlockhash();
  await connection.confirmTransaction(
    { signature, blockhash, lastValidBlockHeight: lvb },
    'confirmed'
  );

  return signature;
}

/**
 * Build a versioned transaction for the RWA program
 * 
 * @deprecated Use wallet adapter sendTransaction with Transaction builder
 */
export async function buildVersionedTransaction(
  connection: Connection,
  instructions: Array<{ keys: Array<{ pubkey: PublicKey; isSigner: boolean; isWritable: boolean }>; data: Buffer }>,
  payer: PublicKey,
  programId: PublicKey,
  signTransaction: (transaction: VersionedTransaction) => Promise<VersionedTransaction>
): Promise<string> {
  const { blockhash } = await connection.getLatestBlockhash();

  const builtInstructions = instructions.map((ix) =>
    new TransactionInstruction({
      programId,
      keys: ix.keys,
      data: ix.data,
    })
  );

  const message = new TransactionMessage({
    payerKey: payer,
    recentBlockhash: blockhash,
    instructions: builtInstructions,
  }).compileToV0Message();

  const transaction = new VersionedTransaction(message);
  const signedTransaction = await signTransaction(transaction);

  const signature = await connection.sendTransaction(signedTransaction, {
    maxRetries: 3,
    skipPreflight: false,
  });

  const { context } = await connection.getSignatureStatus(signature);
  if (!context || !context.slot) {
    throw new Error('Transaction failed');
  }

  return signature;
}
