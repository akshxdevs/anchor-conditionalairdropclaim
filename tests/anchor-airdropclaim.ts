import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AnchorAirdropclaim } from "../target/types/anchor_airdropclaim";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createMint,
  getAccount,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { expect } from "chai";

describe("anchor-airdropclaim", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace
    .anchorAirdropclaim as Program<AnchorAirdropclaim>;
  const user = provider.wallet as anchor.Wallet;
  let nft: PublicKey;
  let escrow: PublicKey;
  let mint: anchor.web3.PublicKey;
  let vaultAta: anchor.web3.PublicKey;
  let userAta: anchor.web3.PublicKey;
  let recipient: anchor.web3.PublicKey;
  let recipientAta: anchor.web3.PublicKey;
  const age = new anchor.BN(21);
  const amount = new anchor.BN(1_000_000_000);
  it("Is initialized for non-members!", async () => {
    nft = Keypair.generate().publicKey;
    [escrow] = await PublicKey.findProgramAddress(
      [Buffer.from("escrow"), nft.toBuffer()],
      program.programId
    );
    const tx = await program.methods
      .initialize(age, false)
      .accounts({
        user: user.publicKey,
        escrow: escrow,
        nft: nft,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    expect.fail("Non Members! Can't claim airdrop..");
  });
  it("Is initialized!", async () => {
    nft = Keypair.generate().publicKey;
    [escrow] = await PublicKey.findProgramAddress(
      [Buffer.from("escrow"), nft.toBuffer()],
      program.programId
    );
    const tx = await program.methods
      .initialize(age, true)
      .accounts({
        user: user.publicKey,
        escrow: escrow,
        nft: nft,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    expect(
      (await program.account.escrow.fetch(escrow)).conditions.member
    ).to.equal(true);
  });
  it("Deposite NFT into the vault", async () => {
    mint = await createMint(
      provider.connection,
      user.payer,
      user.publicKey,
      null,
      9
    );
    userAta = (
      await getOrCreateAssociatedTokenAccount(
        provider.connection,
        user.payer,
        mint,
        user.publicKey
      )
    ).address;
    vaultAta = (
      await getOrCreateAssociatedTokenAccount(
        provider.connection,
        user.payer,
        mint,
        escrow,
        true
      )
    ).address;
    await mintTo(
      provider.connection,
      user.payer,
      mint,
      userAta,
      user.payer,
      Number(amount)
    );
    const tx = await program.methods
      .depositNft(amount)
      .accounts({
        user: user.publicKey,
        userAta: userAta,
        vaultAta: vaultAta,
        escrow: escrow,
        nft: nft,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const vaultbalance = await (
      await getAccount(provider.connection, vaultAta)
    ).amount;
    console.log("Vault Balance: ", Number(vaultbalance));
    expect(Number(vaultbalance)).to.be.equal(1_000_000_000);
  });

  it("Conditions To Check!", async () => {
    const tx = await program.methods
      .conditionsCheck()
      .accounts({
        user: user.publicKey,
        escrow: escrow,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const conditions = (await program.account.escrow.fetch(escrow))
      .conditionsSatisfied;
    expect(conditions).equal(true);
  });
  it("Try to Claim Airdrop After Timeout!", async () => {
    try {
      await new Promise((resolve) => setTimeout(resolve, 11000));
      const tx = await program.methods
        .conditionsCheck()
        .accounts({
          user: user.publicKey,
          escrow: escrow,
          systemProgram: SystemProgram.programId,
        })
        .rpc();
      console.log("Your transaction signature", tx);
    } catch (error) {
      console.error(error.errorMessage);
      expect.fail("Airdrop Failed! Timeout can't claim airdrop");
    }
  });

  it("Claim Airdrop", async () => {
    [recipient] = await PublicKey.findProgramAddress(
      [Buffer.from("receipt"), escrow.toBuffer(), user.publicKey.toBuffer()],
      program.programId
    );
    recipientAta = (
      await getOrCreateAssociatedTokenAccount(
        provider.connection,
        user.payer,
        mint,
        recipient,
        true
      )
    ).address;
    const tx = await program.methods
      .claim()
      .accounts({
        user: user.publicKey,
        recipientAta: recipientAta,
        recipient: user.publicKey,
        vaultAta: vaultAta,
        escrow: escrow,
        nft: nft,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const recipientBalance = (
      await getAccount(provider.connection, recipientAta)
    ).amount;
    console.log("Recipient Balance: ", Number(recipientBalance));
  });
  it("Try To Claim Airdrop more than once!", async () => {
    try {
      const tx = await program.methods
        .claim()
        .accounts({
          user: user.publicKey,
          recipientAta: recipientAta,
          recipient: user.publicKey,
          vaultAta: vaultAta,
          escrow: escrow,
          nft: nft,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        })
        .rpc();
      console.log("Your transaction signature", tx);
      const claimed = (await program.account.escrow.fetch(escrow)).conditions
        .claimed;
      expect(claimed).equal(true);
    } catch (error) {
      console.error(error.errorMessage);
      expect.fail("Airdrop Failed! Already claimed..");
    }
  });
});
