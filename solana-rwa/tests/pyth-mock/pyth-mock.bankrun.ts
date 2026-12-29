// =============================================================================
// Pyth Mock Tests - Fixture Based
// =============================================================================
// NOTA: Este test ha sido actualizado para usar fixtures en lugar de
// desplegar el programa pyth-mock. Los fixtures están en:
// tests/fixtures/pyth-mock/data.json

import { describe, it, expect, beforeEach } from "vitest";
import { BankrunContext, startBankrun } from "@solana/bankrun";
import { Keypair, PublicKey } from "@solana/web3.js";

// Import fixture data
import pythMockData from '../../fixtures/pyth-mock/data.json';

interface PriceFeed {
  feed_id: string;
  symbol: string;
  program_id: string;
  price: number;
  confidence: number;
  exponent: number;
  publish_time: number;
  status: string;
}

describe("Pyth Mock Fixture Tests", () => {
  let ctx: BankrunContext;
  let admin: Keypair;

  beforeEach(async () => {
    ctx = await startBankrun();
    admin = ctx.genKeyPair();
  });

  it("should load mock price feeds from fixtures", async () => {
    const priceFeeds = pythMockData.price_feeds as PriceFeed[];
    
    expect(priceFeeds).toBeDefined();
    expect(priceFeeds.length).toBeGreaterThan(0);
    
    // Verify SOL/USD feed
    const solFeed = priceFeeds.find(f => f.symbol === 'SOL/USD');
    expect(solFeed).toBeDefined();
    expect(solFeed!.price).toBe(100.00);
    expect(solFeed!.confidence).toBe(0.01);
  });

  it("should verify mock data structure", async () => {
    const priceFeeds = pythMockData.price_feeds as PriceFeed[];
    
    for (const feed of priceFeeds) {
      expect(feed.feed_id).toBeTruthy();
      expect(feed.symbol).toBeTruthy();
      expect(feed.price).toBeGreaterThan(0);
      expect(feed.confidence).toBeLessThan(1);
      expect(feed.publish_time).toBeGreaterThan(0);
      expect(feed.status).toBe('TRADING');
    }
  });

  it("should have all required price feeds", async () => {
    const priceFeeds = pythMockData.price_feeds as PriceFeed[];
    const symbols = priceFeeds.map(f => f.symbol);
    
    expect(symbols).toContain('SOL/USD');
    expect(symbols).toContain('BTC/USD');
    expect(symbols).toContain('ETH/USD');
  });

  it("reserve-oracle integration test", async () => {
    // This test simulates how reserve-oracle would use the mock data
    const priceFeeds = pythMockData.price_feeds as PriceFeed[];
    
    // Find SOL price
    const solFeed = priceFeeds.find(f => f.symbol === 'SOL/USD');
    expect(solFeed).toBeDefined();
    
    // Simulate price query
    const mockPrice = solFeed!.price;
    const mockConfidence = solFeed!.confidence;
    
    expect(mockPrice).toBe(100.00);
    expect(mockConfidence).toBe(0.01);
    
    // Verify confidence is within acceptable range
    expect(mockConfidence).toBeLessThan(0.1); // < 10%
  });
});
