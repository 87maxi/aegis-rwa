/**
 * compliance_aggregator Types
 * Generated from: target/idl/compliance_aggregator.json
 */

export const PROGRAM_ID = 'FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD';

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

