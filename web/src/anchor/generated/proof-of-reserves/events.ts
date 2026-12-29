/**
 * proof_of_reserves Events
 * Generated from: target/idl/proof_of_reserves.json
 */

/**
 * List of available events
 */
export const EVENTS = ['AttestationSubmitted', 'AttestationApproved', 'HealthRatioUpdated'];

/**
 * Event data types
 */
export type EventData = {
  AttestationSubmitted: AttestationSubmittedData
  AttestationApproved: AttestationApprovedData
  HealthRatioUpdated: HealthRatioUpdatedData
};

