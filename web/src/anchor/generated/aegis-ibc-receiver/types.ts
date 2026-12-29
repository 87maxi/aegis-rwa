/**
 * aegis_ibc_receiver Types
 * Generated from: target/idl/aegis_ibc_receiver.json
 */

export const PROGRAM_ID = 'E4x5K8mPqJ7nV2wH3fG9bR1cT6yL4uN8sD2aF5hM9xWz';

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

