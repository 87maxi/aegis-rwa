/**
 * credential_issuer Events
 * Generated from: target/idl/credential_issuer.json
 */

/**
 * List of available events
 */
export const EVENTS = ['CredentialIssued', 'CredentialRevoked'];

/**
 * Event data types
 */
export type EventData = {
  CredentialIssued: CredentialIssuedData
  CredentialRevoked: CredentialRevokedData
};

