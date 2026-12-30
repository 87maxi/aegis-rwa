/**
 * aegis_ibc_receiver Events - Simplified
 * Generated from: target/idl/aegis_ibc_receiver.json
 * Note: Simplified to avoid complex type definitions
 */

/**
 * List of available events
 */
export const EVENTS = ['AttestationReceived', 'MerkleRootUpdated', 'ComplianceResponseReceived', 'ReserveAttestationReceived', 'RelayerAuthorityUpdated'];

/**
 * Event data types - Simplified as unknown for type safety
 */
export type EventData = {
  AttestationReceived: unknown
  MerkleRootUpdated: unknown
  MerkleRootReceived: unknown
  ComplianceResponseReceived: unknown
  ReserveAttestationReceived: unknown
  RelayerAuthorityUpdated: unknown
};

/**
 * Simplified event handlers for type safety
 */
export const eventHandlers: Record<string, (data: unknown) => void> = {};
