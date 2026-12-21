// =============================================================================
// Compliance Hook Integration Tests
// =============================================================================

import { describe, it, expect, beforeEach } from "vitest";
import { BankrunContext, startBankrun } from "@solana/bankrun";
import { Keypair, PublicKey } from "@solana/web3.js";
import { getProvider } from "../../anchor/client";

describe("Compliance Hook Integration", () => {
  let ctx: BankrunContext;
  let provider;
  let admin: Keypair;
  let sender: Keypair;
  let receiver: Keypair;
  let complianceHookProgram;
  let identityRegistryProgram;
  let complianceOracleProgram;

  beforeEach(async () => {
    ctx = await startBankrun();
    provider = getProvider();
    admin = ctx.genKeyPair();
    sender = ctx.genKeyPair();
    receiver = ctx.genKeyPair();

    complianceHookProgram = await ctx.loadProgram("compliance_hook");
    identityRegistryProgram = await ctx.loadProgram("identity_registry");
    complianceOracleProgram = await ctx.loadProgram("compliance_oracle");
  });

  it("should initialize and update config", async () => {
    // Initialize
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Verify
    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.authority).toBe(admin.publicKey.toString());
    expect(config.kycRequired).toBe(true);
    expect(config.ofacCheck).toBe(true);
  });

  it("should block transfers when paused", async () => {
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceHookProgram.methods.emergencyPause()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.paused).toBe(true);
    // TODO: Test that transfer_hook blocks
  });

  it("should allow transfers when unpaused", async () => {
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceHookProgram.methods.emergencyPause()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceHookProgram.methods.unpause()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.paused).toBe(false);
    // TODO: Test that transfer_hook allows
  });

  it("should validate OFAC compliance", async () => {
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceOracleProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const sanctionedAddress = Keypair.generate().publicKey;
    await complianceOracleProgram.methods.updateOfacList(
      [sanctionedAddress.toString()]
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Check compliance status
    const status = await complianceOracleProgram.methods.getComplianceStatus(
      sanctionedAddress
    )
      .accounts({})
      .view();

    expect(status.isSanctioned).toBe(true);
    expect(status.isStale).toBe(false);
  });

  it("should validate KYC compliance (placeholder)", async () => {
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // TODO: Register sender and receiver in identity registry
    // TODO: Verify can_transfer() returns true

    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.kycRequired).toBe(true);
  });

  it("should handle multiple config updates", async () => {
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // First update
    await complianceHookProgram.methods.updateConfig({
      kycRequired: false,
      ofacCheck: true,
      maxTransferAmount: new Number(1000),
    })
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    let config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.kycRequired).toBe(false);
    expect(config.maxTransferAmount).toEqual(new Number(1000));

    // Second update
    await complianceHookProgram.methods.updateConfig({
      kycRequired: true,
      ofacCheck: false,
      maxTransferAmount: null,
    })
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.kycRequired).toBe(true);
    expect(config.ofacCheck).toBe(false);
    expect(config.maxTransferAmount).toBeNull();
  });

  it("should reject unauthorized operations", async () => {
    const unauthorized = ctx.genKeyPair();

    await expect(
      complianceHookProgram.methods.emergencyPause()
        .accounts({ authority: unauthorized.publicKey })
        .signers([unauthorized])
        .rpc()
    ).rejects.toThrow("Unauthorized");

    await expect(
      complianceHookProgram.methods.unpause()
        .accounts({ authority: unauthorized.publicKey })
        .signers([unauthorized])
        .rpc()
    ).rejects.toThrow("Unauthorized");

    await expect(
      complianceHookProgram.methods.updateConfig({
        kycRequired: false,
        ofacCheck: false,
        maxTransferAmount: null,
      })
        .accounts({ authority: unauthorized.publicKey })
        .signers([unauthorized])
        .rpc()
    ).rejects.toThrow("Unauthorized");
  });

  it("should emit events correctly", async () => {
    const events: string[] = [];

    ctx.connection.onLogs(complianceHookProgram.programId, (logs) => {
      if (logs.logMessages.some((msg: string) => 
        msg.includes("ConfigInitialized") || 
        msg.includes("EmergencyPauseActivated") ||
        msg.includes("EmergencyUnpaused"))) {
        events.push("event");
      }
    });

    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceHookProgram.methods.emergencyPause()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceHookProgram.methods.unpause()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    expect(events.length).toBeGreaterThan(0);
  });

  it("should handle config with max transfer amount", async () => {
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceHookProgram.methods.updateConfig({
      kycRequired: true,
      ofacCheck: true,
      maxTransferAmount: new Number(50000),
    })
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.maxTransferAmount).toEqual(new Number(50000));
    // TODO: Test that transfer_hook blocks transfers > 50000
  });

  it("should handle emergency pause with reason", async () => {
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceHookProgram.methods.emergencyPause()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.paused).toBe(true);
    expect(config.pauseReason).toBe("Emergency pause activated");
  });
});
