// =============================================================================
// Reserve Oracle Tests
// =============================================================================

import { describe, it, expect, beforeEach } from "vitest";
import { BankrunContext, startBankrun } from "@solana/bankrun";
import { Keypair } from "@solana/web3.js";

describe("Reserve Oracle Tests", () => {
  let ctx: BankrunContext;
  let admin: Keypair;
  let custodian1: Keypair;
  let custodian2: Keypair;
  let custodian3: Keypair;
  let reserveOracleProgram;

  beforeEach(async () => {
    ctx = await startBankrun();
    admin = ctx.genKeyPair();
    custodian1 = ctx.genKeyPair();
    custodian2 = ctx.genKeyPair();
    custodian3 = ctx.genKeyPair();

    reserveOracleProgram = await ctx.loadProgram("reserve_oracle");
  });

  it("should initialize attestation", async () => {
    const custodians = [
      custodian1.publicKey,
      custodian2.publicKey,
      custodian3.publicKey,
    ];

    await reserveOracleProgram.methods.initializeAttestation(
      new Number(1000000),  // Total reserves
      new Number(950000),   // Total supply (95% backing)
      custodians
    )
      .accounts({
        authority: admin.publicKey,
      })
      .signers([admin])
      .rpc();

    const attestation = await reserveOracleProgram.account.attestation.fetch(
      reserveOracleProgram.pda("attestation").address
    );

    expect(attestation.totalReserves).toEqual(new Number(1000000));
    expect(attestation.totalSupply).toEqual(new Number(950000));
    expect(attestation.custodians).toEqual(
      custodians.map(c => c.toString())
    );
    expect(attestation.quorumReached).toBe(false);
  });

  it("should sign attestation", async () => {
    const custodians = [
      custodian1.publicKey,
      custodian2.publicKey,
      custodian3.publicKey,
    ];

    // Initialize
    await reserveOracleProgram.methods.initializeAttestation(
      new Number(1000000),
      new Number(950000),
      custodians
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Sign with custodian1
    await reserveOracleProgram.methods.signAttestation()
      .accounts({ custodian: custodian1.publicKey })
      .signers([custodian1])
      .rpc();

    const attestation = await reserveOracleProgram.account.attestation.fetch(
      reserveOracleProgram.pda("attestation").address
    );

    expect(attestation.signatureCount).toEqual(new Number(1));
    expect(attestation.signatures[0]).toBe(custodian1.publicKey.toString());
  });

  it("should reach quorum with 3 signatures", async () => {
    const custodians = [
      custodian1.publicKey,
      custodian2.publicKey,
      custodian3.publicKey,
    ];

    // Initialize
    await reserveOracleProgram.methods.initializeAttestation(
      new Number(1000000),
      new Number(950000),
      custodians
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Sign with all 3 custodians
    await reserveOracleProgram.methods.signAttestation()
      .accounts({ custodian: custodian1.publicKey })
      .signers([custodian1])
      .rpc();

    await reserveOracleProgram.methods.signAttestation()
      .accounts({ custodian: custodian2.publicKey })
      .signers([custodian2])
      .rpc();

    await reserveOracleProgram.methods.signAttestation()
      .accounts({ custodian: custodian3.publicKey })
      .signers([custodian3])
      .rpc();

    const attestation = await reserveOracleProgram.account.attestation.fetch(
      reserveOracleProgram.pda("attestation").address
    );

    expect(attestation.quorumReached).toBe(true);
    expect(attestation.signatureCount).toEqual(new Number(3));
  });

  it("should reject unauthorized signature", async () => {
    const unauthorized = ctx.genKeyPair();
    const custodians = [custodian1.publicKey];

    await reserveOracleProgram.methods.initializeAttestation(
      new Number(1000000),
      new Number(950000),
      custodians
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await expect(
      reserveOracleProgram.methods.signAttestation()
        .accounts({ custodian: unauthorized.publicKey })
        .signers([unauthorized])
        .rpc()
    ).rejects.toThrow("NotAuthorizedCustodian");
  });

  it("should reject double signing", async () => {
    const custodians = [custodian1.publicKey];

    await reserveOracleProgram.methods.initializeAttestation(
      new Number(1000000),
      new Number(950000),
      custodians
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // First sign
    await reserveOracleProgram.methods.signAttestation()
      .accounts({ custodian: custodian1.publicKey })
      .signers([custodian1])
      .rpc();

    // Try to sign again
    await expect(
      reserveOracleProgram.methods.signAttestation()
        .accounts({ custodian: custodian1.publicKey })
        .signers([custodian1])
        .rpc()
    ).rejects.toThrow("AlreadySigned");
  });

  it("should update attestation after quorum", async () => {
    const custodians = [
      custodian1.publicKey,
      custodian2.publicKey,
      custodian3.publicKey,
    ];

    // Initialize
    await reserveOracleProgram.methods.initializeAttestation(
      new Number(1000000),
      new Number(950000),
      custodians
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    // Sign all 3
    for (const cust of [custodian1, custodian2, custodian3]) {
      await reserveOracleProgram.methods.signAttestation()
        .accounts({ custodian: cust.publicKey })
        .signers([cust])
        .rpc();
    }

    // Update attestation
    await reserveOracleProgram.methods.updateAttestation(
      new Number(1100000),  // New reserves
      new Number(1000000)   // New supply
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    const attestation = await reserveOracleProgram.account.attestation.fetch(
      reserveOracleProgram.pda("attestation").address
    );

    expect(attestation.totalReserves).toEqual(new Number(1100000));
    expect(attestation.totalSupply).toEqual(new Number(1000000));
    expect(attestation.signatureCount).toEqual(new Number(0)); // Reset
  });

  it("should reject update without quorum", async () => {
    const custodians = [custodian1.publicKey];

    await reserveOracleProgram.methods.initializeAttestation(
      new Number(1000000),
      new Number(950000),
      custodians
    )
      .accounts({ authority: admin.publicKey })
      .signers([admin])
      .rpc();

    await expect(
      reserveOracleProgram.methods.updateAttestation(
        new Number(1100000),
        new Number(1000000)
      )
        .accounts({ authority: admin.publicKey })
        .signers([admin])
        .rpc()
    ).rejects.toThrow("NoQuorum");
  });
});
