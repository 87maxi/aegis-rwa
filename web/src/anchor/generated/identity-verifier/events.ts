/**
 * identity_verifier Events
 * Generated from: target/idl/identity_verifier.json
 */

/**
 * List of available events
 */
export const EVENTS = ['MerkleRootUpdated', 'ProofVerified', 'ProofRejected'];

/**
 * Event data types
 */
export type EventData = {
  MerkleRootUpdated: MerkleRootUpdatedData
  ProofVerified: ProofVerifiedData
  ProofRejected: ProofRejectedData
};

