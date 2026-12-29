/**
 * compliance_oracle Events
 * Generated from: target/idl/compliance_oracle.json
 */

/**
 * List of available events
 */
export const EVENTS = ['OFACListUpdated', 'PEPCheckToggled', 'ComplianceStatusUpdated'];

/**
 * Event data types
 */
export type EventData = {
  OFACListUpdated: OFACListUpdatedData
  PEPCheckToggled: PEPCheckToggledData
  ComplianceStatusUpdated: ComplianceStatusUpdatedData
};

