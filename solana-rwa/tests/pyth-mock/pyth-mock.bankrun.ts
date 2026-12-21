// =============================================================================
// Pyth Mock Tests
// =============================================================================

import { describe, it, expect, beforeEach } from "vitest";
import { BankrunContext, startBankrun } from "@solana/bankrun";
import { Keypair } from "@solana/web3.js";

describe("Pyth Mock Tests", () => {
  let ctx: BankrunContext;
  let admin: Keypair;
  let pythMockProgram;

  beforeEach(async () => {
    ctx = await startBankrun();
    admin = ctx.genKeyPair();
    pythMockProgram = await ctx.loadProgram("pyth_mock");
  });

  it("should initialize price feed", async () => {
    const feedId = Keypair.generate().publicKey;
    
    await pythMockProgram.methods.initializeFeed(
      feedId,
      new Number(50000),  // $50,000 (9 decimals)
      new Number(100),    // 1% confidence
      new Number(-8)      // Expo
    )
      .accounts({
        authority: admin.publicKey,
      })
      .signers([admin])
      .rpc();

    const feed = await pythMockProgram.account.priceFeed.fetch(
      pythMockProgram.pda("feed", { feedId }).address
    );

    expect(feed.feedId).toBe(feedId.toString());
    expect(feed.price).toEqual(new Number(50000));
    expect(feed.confidence).toEqual(new Number(100));
    expect(feed.expo).toEqual(new Number(-8));
  });

  it("should update price", async () => {
    const feedId = Keypair.generate().publicKey;
    
    // Initialize
    await pythMockProgram.methods.initializeFeed(
      feedId,
      new Number(50000),
      new Number(100),
      new Number(-8)
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Update
    await pythMockProgram.methods.updatePrice(
      feedId,
      new Number(55000),  // $55,000
      new Number(50)      // 0.5% confidence
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const feed = await pythMockProgram.account.priceFeed.fetch(
      pythMockProgram.pda("feed", { feedId }).address
    );

    expect(feed.price).toEqual(new Number(55000));
    expect(feed.confidence).toEqual(new Number(50));
  });

  it("should detect stale price", async () => {
    const feedId = Keypair.generate().publicKey;
    
    await pythMockProgram.methods.initializeFeed(
      feedId,
      new Number(50000),
      new Number(100),
      new Number(-8)
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Wait for staleness (> 60 seconds)
    await new Promise(r => setTimeout(r, 70000));

    const priceInfo = await pythMockProgram.methods.getPrice(feedId)
      .accounts({})
      .view();

    expect(priceInfo.isStale).toBe(true);
    expect(priceInfo.staleness).toBeGreaterThan(60);
  });
});
