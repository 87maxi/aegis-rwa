/**
 * aegis_ibc_receiver Events
 * Generated from: target/idl/aegis_ibc_receiver.json
 */

/**
 * List of available events
 */
export const EVENTS = ['AttestationReceived', 'MerkleRootUpdated'];

/**
 * Event data types
 */
export type EventData = {
  AttestationReceived: AttestationReceivedData
  MerkleRootUpdated: MerkleRootUpdatedData
};

