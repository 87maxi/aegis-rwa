/**
 * Events - Simplified
 */

export const EVENTS = ['Event1', 'Event2'];

export type EventData = {
  Event1: unknown
  Event2: unknown
};

export const eventHandlers: Record<string, (data: unknown) => void> = {};
