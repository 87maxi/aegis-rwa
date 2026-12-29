/**
 * compliance_hook_refactor Events
 * Generated from: target/idl/compliance_hook_refactor.json
 */

/**
 * List of available events
 */
export const EVENTS = ['ConfigInitialized', 'ConfigUpdated', 'EmergencyPauseActivated', 'EmergencyUnpaused', 'TransferValidated', 'TransferComplianceCheck'];

/**
 * Event data types
 */
export type EventData = {
  ConfigInitialized: ConfigInitializedData
  ConfigUpdated: ConfigUpdatedData
  EmergencyPauseActivated: EmergencyPauseActivatedData
  EmergencyUnpaused: EmergencyUnpausedData
  TransferValidated: TransferValidatedData
  TransferComplianceCheck: TransferComplianceCheckData
};

