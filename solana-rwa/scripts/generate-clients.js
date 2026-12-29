#!/usr/bin/env node
/**
 * generate-clients.js
 * 
 * Simplified version that generates basic TypeScript clients from IDLs.
 * 
 * Usage:
 *   node scripts/generate-clients.js
 */

const fs = require('fs');
const path = require('path');

const PROJECT_ROOT = path.join(__dirname, '..', '..');
const WEB_DIR = path.join(PROJECT_ROOT, 'web', 'src', 'anchor', 'generated');
const IDL_DIR = path.join(__dirname, '..', 'target', 'idl');

const PROGRAMS = [
  'token_manager',
  'identity_verifier',
  'compliance_hook_refactor',
  'compliance_aggregator',
  'compliance_oracle',
  'credential_issuer',
  'pyth_mock',
  'reserve_oracle',
  'aegis_ibc_receiver',
  'proof_of_reserves'
];

function ensureDirectory(dir) {
  if (!fs.existsSync(dir)) {
    fs.mkdirSync(dir, { recursive: true });
  }
}

function generateTypesFile(name, idl) {
  const pascalName = name
    .split('_')
    .map(w => w.charAt(0).toUpperCase() + w.slice(1))
    .join('');

  return `/**
 * ${name} Types
 * Generated from: target/idl/${name}.json
 */

export const PROGRAM_ID = '${idl.address}';

export interface IDL {
  address: string;
  metadata: {
    name: string;
    version: string;
    spec: string;
  };
  instructions: Instruction[];
  accounts: Account[];
  events: Event[];
  errors: Error[];
}

export interface Instruction {
  name: string;
  discriminator: number[];
  accounts: AccountRef[];
  args: Arg[];
}

export interface AccountRef {
  name: string;
  isSigner: boolean;
  isWritable: boolean;
}

export interface Arg {
  name: string;
  type: string;
}

export interface Account {
  name: string;
  discriminator: number[];
  fields: Field[];
}

export interface Field {
  name: string;
  type: string;
}

export interface Event {
  name: string;
  discriminator: number[];
  fields: Field[];
}

export interface Error {
  code: number;
  name: string;
  msg: string;
}

`;
}

function generateInstructionsFile(name, idl) {
  const instructions = idl.instructions.map(i => i.name).join(', ');

  return `/**
 * ${name} Instructions
 * Generated from: target/idl/${name}.json
 */

import { PublicKey } from '@solana/web3.js';

export const PROGRAM_ID = '${idl.address}';

/**
 * List of available instructions
 */
export const INSTRUCTIONS = [${idl.instructions.map(i => `'${i.name}'`).join(', ')}];

/**
 * Build an instruction (simplified - use IDL for proper construction)
 */
export function buildInstruction(
  instruction: string,
  accounts: Record<string, PublicKey>,
  data: Uint8Array = new Uint8Array()
): {
  programId: string;
  keys: Array<{ pubkey: PublicKey; isSigner: boolean; isWritable: boolean }>;
  data: Uint8Array;
} {
  return {
    programId: PROGRAM_ID,
    keys: Object.entries(accounts).map(([name, pubkey]) => ({
      pubkey,
      isSigner: false,
      isWritable: false
    })),
    data
  };
}

`;
}

function generateEventsFile(name, idl) {
  const events = idl.events.map(e => e.name).join(', ');

  return `/**
 * ${name} Events
 * Generated from: target/idl/${name}.json
 */

/**
 * List of available events
 */
export const EVENTS = [${idl.events.map(e => `'${e.name}'`).join(', ')}];

/**
 * Event data types
 */
export type EventData = {
  ${idl.events.map(e => `${e.name}: ${e.name}Data`).join('\n  ')}
};

`;
}

function generateAccountsFile(name, idl) {
  const accounts = idl.accounts.map(a => a.name).join(', ');

  return `/**
 * ${name} Accounts
 * Generated from: target/idl/${name}.json
 */

/**
 * List of available accounts
 */
export const ACCOUNTS = [${idl.accounts.map(a => `'${a.name}'`).join(', ')}];

`;
}

function generateIndexFile(name, idl) {
  const pascalName = name
    .split('_')
    .map(w => w.charAt(0).toUpperCase() + w.slice(1))
    .join('');

  return `/**
 * ${name} Client
 * Generated from: target/idl/${name}.json
 *
 * Usage:
 *   import { PROGRAM_ID, INSTRUCTIONS } from '@/anchor/generated/${name}';
 *   import { Connection, PublicKey } from '@solana/web3.js';
 */

export { PROGRAM_ID } from './types';
export { INSTRUCTIONS } from './instructions';
export { EVENTS } from './events';
export { ACCOUNTS } from './accounts';

export * from './types';
export * from './instructions';
export * from './events';
export * from './accounts';

`;
}

function generateIDLOutput(progName, idlPath) {
  const idl = JSON.parse(fs.readFileSync(idlPath, 'utf-8'));
  const outputDir = path.join(WEB_DIR, progName.replace(/_/g, '-'));

  ensureDirectory(outputDir);

  // Write files
  fs.writeFileSync(path.join(outputDir, 'types.ts'), generateTypesFile(progName, idl));
  fs.writeFileSync(path.join(outputDir, 'instructions.ts'), generateInstructionsFile(progName, idl));
  fs.writeFileSync(path.join(outputDir, 'events.ts'), generateEventsFile(progName, idl));
  fs.writeFileSync(path.join(outputDir, 'accounts.ts'), generateAccountsFile(progName, idl));
  fs.writeFileSync(path.join(outputDir, 'index.ts'), generateIndexFile(progName, idl));

  console.log(`  ✓ Generated: ${progName.replace(/_/g, '-').padEnd(35)} (${idl.instructions.length} instructions)`);
}

function main() {
  console.log('🎨 Generating TypeScript clients from IDLs...\n');

  if (!fs.existsSync(WEB_DIR)) {
    console.log(`Creating output directory: ${WEB_DIR}`);
    ensureDirectory(WEB_DIR);
  }

  if (!fs.existsSync(IDL_DIR)) {
    console.log(`❌ IDL directory not found: ${IDL_DIR}`);
    console.log('   Please run: node scripts/generate-stub-idls.js');
    process.exit(1);
  }

  let successCount = 0;
  let failCount = 0;

  PROGRAMS.forEach(progName => {
    const idlPath = path.join(IDL_DIR, `${progName}.json`);

    if (fs.existsSync(idlPath)) {
      try {
        generateIDLOutput(progName, idlPath);
        successCount++;
      } catch (err) {
        console.log(`  ✗ Failed: ${progName} - ${err.message}`);
        failCount++;
      }
    } else {
      console.log(`  ⚠️  Skipped: ${progName} (IDL not found)`);
    }
  });

  console.log(`\n✅ Generation complete!`);
  console.log(`   ✓ Success: ${successCount}`);
  console.log(`   ✗ Failed: ${failCount}`);
  console.log(`   Output: ${WEB_DIR}/`);
}

main();
