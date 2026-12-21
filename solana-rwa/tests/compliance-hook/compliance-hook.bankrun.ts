// =============================================================================
// compliance-hook Tests (Mollusk Integration Tests)
// =============================================================================

import { describe, it, expect, beforeEach } from "vitest";
import { BankrunContext, startBankrun } from "@solana/bankrun";
import { Keypair, PublicKey } from "@solana/web3.js";
import { getProvider } from "../anchor/client";

describe("Compliance Hook Tests", () => {
  let ctx: BankrunContext;
  let provider;
  let admin: Keypair;
  let complianceHookProgram;

  beforeEach(async () => {
    ctx = await startBankrun();
    provider = getProvider();
    admin = ctx.genKeyPair();
    complianceHookProgram = await ctx.loadProgram("compliance_hook");
  });

  // Test 1: Initialize Config
  it("should initialize config account", async () => {
    const tx = await complianceHookProgram.methods.initialize()
      .accounts({
        authority: admin.publicKey,
      })
      .signers([admin])
      .rpc();

    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.authority).toBe(admin.publicKey.toString());
    expect(config.paused).toBe(false);
    expect(config.kycRequired).toBe(true);
    expect(config.ofacCheck).toBe(true);
  });

  // Test 2: Update Config
  it("should update config rules", async () => {
    // First initialize
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Then update
    await complianceHookProgram.methods.updateConfig({
      kycRequired: false,
      ofacCheck: false,
      maxTransferAmount: new Number(1000),
    })
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.kycRequired).toBe(false);
    expect(config.ofacCheck).toBe(false);
    expect(config.maxTransferAmount).toEqual(new Number(1000));
  });

  // Test 3: Emergency Pause
  it("should activate emergency pause", async () => {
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

  // Test 4: Unpause
  it("should unpauser transfers", async () => {
    // Pause first
    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await complianceHookProgram.methods.emergencyPause()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Then unpause
    await complianceHookProgram.methods.unpause()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const config = await complianceHookProgram.account.configAccount.fetch(
      complianceHookProgram.pda("config").address
    );

    expect(config.paused).toBe(false);
    expect(config.pauseReason).toBe("");
  });

  // Test 5: Unauthorized access
  it("should reject unauthorized pause", async () => {
    const unauthorized = ctx.genKeyPair();
    
    await expect(
      complianceHookProgram.methods.emergencyPause()
        .accounts({ authority: unauthorized.publicKey })
        .signers([unauthorized])
        .rpc()
    ).rejects.toThrow("Unauthorized");
  });

  // Test 6: Emergency pause blocks transfers (placeholder for integration)
  it("should emit ConfigInitialized event", async () => {
    const events: any[] = [];
    
    ctx.connection.onLogs(complianceHookProgram.programId, (logs) => {
      if (logs.logMessages.some((msg: string) => msg.includes("ConfigInitialized"))) {
        events.push({ type: "ConfigInitialized" });
      }
    });

    await complianceHookProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    expect(events.length).toBeGreaterThan(0);
  });
});
