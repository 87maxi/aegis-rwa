/**
 * compliance_aggregator Events - Simplified
 */

export const EVENTS = ['ModuleAdded', 'ModuleRemoved', 'ModulesRebalanced'];

export type EventData = {
  ModuleAdded: unknown
  ModuleRemoved: unknown
  ModulesRebalanced: unknown
};

export const eventHandlers: Record<string, (data: unknown) => void> = {};

