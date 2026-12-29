/**
 * token_manager Events
 * Generated from: target/idl/token_manager.json
 */

/**
 * List of available events
 */
export const EVENTS = ['MintInitialized', 'MintTokensEvent', 'BurnTokensEvent', 'AccountFrozenEvent', 'AccountUnfrozenEvent'];

/**
 * Event data types
 */
export type EventData = {
  MintInitialized: MintInitializedData
  MintTokensEvent: MintTokensEventData
  BurnTokensEvent: BurnTokensEventData
  AccountFrozenEvent: AccountFrozenEventData
  AccountUnfrozenEvent: AccountUnfrozenEventData
};

