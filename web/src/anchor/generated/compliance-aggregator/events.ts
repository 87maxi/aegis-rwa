/**
 * compliance_aggregator Events
 * Generated from: target/idl/compliance_aggregator.json
 */

/**
 * List of available events
 */
export const EVENTS = ['ModuleAdded', 'ModuleRemoved', 'ModulesRebalanced'];

/**
 * Event data types
 */
export type EventData = {
  ModuleAdded: ModuleAddedData
  ModuleRemoved: ModuleRemovedData
  ModulesRebalanced: ModulesRebalancedData
};

