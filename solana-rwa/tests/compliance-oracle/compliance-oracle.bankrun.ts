// =============================================================================
// Compliance Oracle Tests
// =============================================================================

import { describe, it, expect, beforeEach } from "vitest";
import { BankrunContext, startBankrun } from "@solana/bankrun";
import { Keypair } from "@solana/web3.js";

describe("Compliance Oracle Tests", () => {
  let ctx: BankrunContext;
  let admin: Keypair;
  let sanctionedWallet: Keypair;
  let compliantWallet: Keypair;
  let complianceOracleProgram;

  beforeEach(async () => {
    ctx = await startBankrun();
    admin = ctx.genKeyPair();
    sanctionedWallet = ctx.genKeyPair();
    compliantWallet = ctx.genKeyPair();

    complianceOracleProgram = await ctx.loadProgram("compliance_oracle");
  });

  it("should initialize oracle", async () => {
    await complianceOracleProgram.methods.initialize()
      .accounts({
        authority: admin.publicKey,
      })
      .signers([admin])
      .rpc();

    const oracle = await complianceOracleProgram.account.complianceOracle.fetch(
      complianceOracleProgram.pda("oracle").address
    );

    expect(oracle.authority).toBe(admin.publicKey.toString());
    expect(oracle.ofacListVersion).toEqual(new Number(0));
    expect(oracle.pepEnabled).toBe(true);
    expect(oracle.maxStaleness).toEqual(new Number(604800)); // 7 days
  });

  it("should update OFAC list", async () => {
    await complianceOracleProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const sanctionedAddresses = [
      sanctionedWallet.publicKey,
      Keypair.generate().publicKey,
    ];

    await complianceOracleProgram.methods.updateOfacList(
      sanctionedAddresses.map(a => a.toString())
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const oracle = await complianceOracleProgram.account.complianceOracle.fetch(
      complianceOracleProgram.pda("oracle").address
    );

    expect(oracle.ofacListVersion).toEqual(new Number(1));
    expect(oracle.sanctionedCount).toEqual(new Number(2));
  });

  it("should check sanctioned wallet", async () => {
    await complianceOracleProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const sanctionedAddresses = [sanctionedWallet.publicKey];

    await complianceOracleProgram.methods.updateOfacList(
      sanctionedAddresses.map(a => a.toString())
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const status = await complianceOracleProgram.methods.getComplianceStatus(
      sanctionedWallet.publicKey
    )
      .accounts({})
      .view();

    expect(status.isSanctioned).toBe(true);
    expect(status.version).toEqual(new Number(1));
    expect(status.pepEnabled).toBe(true);
  });

  it("should check compliant wallet", async () => {
    await complianceOracleProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const sanctionedAddresses = [sanctionedWallet.publicKey];

    await complianceOracleProgram.methods.updateOfacList(
      sanctionedAddresses.map(a => a.toString())
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const status = await complianceOracleProgram.methods.getComplianceStatus(
      compliantWallet.publicKey
    )
      .accounts({})
      .view();

    expect(status.isSanctioned).toBe(false);
  });

  it("should toggle PEP check", async () => {
    await complianceOracleProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Disable PEP
    await complianceOracleProgram.methods.togglePepCheck(false)
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const oracle = await complianceOracleProgram.account.complianceOracle.fetch(
      complianceOracleProgram.pda("oracle").address
    );

    expect(oracle.pepEnabled).toBe(false);

    // Enable PEP
    await complianceOracleProgram.methods.togglePepCheck(true)
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const oracle2 = await complianceOracleProgram.account.complianceOracle.fetch(
      complianceOracleProgram.pda("oracle").address
    );

    expect(oracle2.pepEnabled).toBe(true);
  });

  it("should detect stale OFAC list", async () => {
    await complianceOracleProgram.methods.initialize()
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const sanctionedAddresses = [sanctionedWallet.publicKey];

    await complianceOracleProgram.methods.updateOfacList(
      sanctionedAddresses.map(a => a.toString())
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Wait for staleness (> 7 days)
    await new Promise(r => setTimeout(r, 610000)); // 10 minutes for testing

    const status = await complianceOracleProgram.methods.getComplianceStatus(
      sanctionedWallet.publicKey
    )
      .accounts({})
      .view();

    expect(status.isStale).toBe(true);
    expect(status.staleness).toBeGreaterThan(604800);
  });
});
