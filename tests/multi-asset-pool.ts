import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MultiAssetPool } from "../target/types/multi_asset_pool";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { createMint, getOrCreateAssociatedTokenAccount, mintTo, TOKEN_PROGRAM_ID } from "@solana/spl-token";
import { ASSOCIATED_PROGRAM_ID } from "@coral-xyz/anchor/dist/cjs/utils/token";

let provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);

const program = anchor.workspace.multiAssetPool as Program<MultiAssetPool>;

const DEVNET_PRICE_FEED_IDS = {
  SOL_USD: "J83w4HKfqxwcq3BEMMkPFSppX3gqekLyLJBexebFVkix",  // SOL/USD devnet
  BTC_USD: "HovQMDrbAgAYPCmHVSrezcSmkMtXSSUsLDFANExrZh2J",  // BTC/USD devnet  
  ETH_USD: "EdVCmQ9FSPcVe5YySXDPCRmc8aDQLKJ9xvYBMZPie1Vw",  // ETH/USD devnet
  USDC_USD: "5SSkXsEKQepHHAewytPVwdej4epN1nxgLVM84L4KXgy7" // USDC/USD devnet
};

function getPriceFeedAccount(feedId: string): PublicKey {
  return new PublicKey(feedId);
}

const POOL_ID = new anchor.BN(444);
let mintA: PublicKey;
let mintB: PublicKey;
let mintC: PublicKey;
let mintD: PublicKey;
let multiAssetPoolAccount: PublicKey;
let lpMint: PublicKey;
let tokenVaultA: PublicKey;
let tokenVaultB: PublicKey;
let tokenVaultC: PublicKey;
let tokenVaultD: PublicKey;
let liquiditProviderAta: PublicKey;
let liquidityProviderLpMintAta: PublicKey;

let liquidityProviderAccountInfo: PublicKey;

let liquidityProviderAtaTokenB: PublicKey;
let liquidityProviderAtaTokenC: PublicKey;
let liquidityProviderAtaTokenD: PublicKey;

let providerProvidingMintAta: PublicKey;
let providerWantedMintAta: PublicKey;

let swapAccountInfo: PublicKey;
let swapVaultFee: PublicKey;

let priceFeedA: PublicKey;
let priceFeedB: PublicKey;
let priceFeedC: PublicKey;
let priceFeedD: PublicKey;
let poolPriceInfoAccount: PublicKey;

before(async () => {
  mintA = await createMint (
    provider.connection,
    provider.wallet.payer,
    provider.wallet.publicKey,
    null,
    6
  );

  mintB = await createMint (
    provider.connection,
    provider.wallet.payer,
    provider.wallet.publicKey,
    null,
    6
  );

  mintC = await createMint (
    provider.connection,
    provider.wallet.payer,
    provider.wallet.publicKey,
    null,
    6
  );

  mintD = await createMint (
    provider.connection,
    provider.wallet.payer,
    provider.wallet.publicKey,
    null,
    6
  );

  [multiAssetPoolAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("multi_asset_pool"), provider.wallet.publicKey.toBuffer(), POOL_ID.toArrayLike(Buffer, "le", 8)],
    program.programId
  );

  [lpMint] = PublicKey.findProgramAddressSync(
    [Buffer.from("lp_mint"), provider.wallet.publicKey.toBuffer(), POOL_ID.toArrayLike(Buffer, "le", 8)],
    program.programId
  );

  [tokenVaultA] = PublicKey.findProgramAddressSync(
    [Buffer.from("token_vault"), mintA.toBuffer(), POOL_ID.toArrayLike(Buffer, "le", 8)],
    program.programId
  );

  [tokenVaultB] = PublicKey.findProgramAddressSync(
    [Buffer.from("token_vault"), mintB.toBuffer(), POOL_ID.toArrayLike(Buffer, "le", 8)],
    program.programId
  );

  [tokenVaultC] = PublicKey.findProgramAddressSync(
    [Buffer.from("token_vault"), mintC.toBuffer(), POOL_ID.toArrayLike(Buffer, "le", 8)],
    program.programId
  );

  [tokenVaultD] = PublicKey.findProgramAddressSync(
    [Buffer.from("token_vault"), mintD.toBuffer(), POOL_ID.toArrayLike(Buffer, "le", 8)],
    program.programId
  );

  [liquidityProviderAccountInfo] = PublicKey.findProgramAddressSync(
    [Buffer.from("liquidity_provider_account_info"), provider.wallet.publicKey.toBuffer()],
    program.programId
  );

  let liquiditProviderAtaAccount = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    provider.wallet.payer,
    mintA,
    provider.wallet.publicKey,
  );

  liquiditProviderAta = liquiditProviderAtaAccount.address;

  let liquidityProviderMintBata = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    provider.wallet.payer,
    mintB,
    provider.wallet.publicKey,
  );

  liquidityProviderAtaTokenB = liquidityProviderMintBata.address;

  let liquidityProviderMintCata = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    provider.wallet.payer,
    mintC,
    provider.wallet.publicKey,
  );

  liquidityProviderAtaTokenC = liquidityProviderMintCata.address;

  let liquidityProviderMintData = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    provider.wallet.payer,
    mintD,
    provider.wallet.publicKey,
  );

  liquidityProviderAtaTokenD = liquidityProviderMintData.address;

  [swapAccountInfo] = PublicKey.findProgramAddressSync(
    [Buffer.from("swap_account_info"), provider.wallet.publicKey.toBuffer()],
    program.programId
  );

  [swapVaultFee] = PublicKey.findProgramAddressSync(
    [Buffer.from("swap_fees_vault"), multiAssetPoolAccount.toBuffer()],
    program.programId
  )

  let providerProvidingMintAtaAccount = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    provider.wallet.payer,
    mintA,
    provider.wallet.publicKey,
  );

  providerProvidingMintAta = providerProvidingMintAtaAccount.address;

  let providerWantedMintBAtaAccount = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    provider.wallet.payer,
    mintB,
    provider.wallet.publicKey,
  );

  providerWantedMintAta = providerWantedMintBAtaAccount.address;

  // Use devnet price feeds
  priceFeedA = getPriceFeedAccount(DEVNET_PRICE_FEED_IDS.SOL_USD);
  priceFeedB = getPriceFeedAccount(DEVNET_PRICE_FEED_IDS.BTC_USD);
  priceFeedC = getPriceFeedAccount(DEVNET_PRICE_FEED_IDS.ETH_USD);
  priceFeedD = getPriceFeedAccount(DEVNET_PRICE_FEED_IDS.USDC_USD);

  [poolPriceInfoAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("pool_price_info"), multiAssetPoolAccount.toBuffer()],
    program.programId
  );

})

describe("multi-asset-pool", () => {

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initialize().rpc();
    console.log("Your transaction signature", tx);
  });

  it("Initialize Multi Asset Liquidity Pool", async () => {
    const tx = await program.methods.initializeMultiAssetPool(POOL_ID).accountsPartial({
      admin: provider.wallet.publicKey,
      mintA,
      mintB,
      mintC,
      mintD,
      multiAssetPoolAccount,
      lpMint,
      tokenVaultA,
      tokenVaultB,
      tokenVaultC,
      tokenVaultD,
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transacstion Signature: ${tx}`);
  });

  it("Initialize Liquidity Provider", async () => {
    const tx = await program.methods.initializeLiquidityProvider().accountsPartial({
      provider: provider.wallet.publicKey,
      liquidityProviderAccountInfo,
      systemProgram: SystemProgram.programId,
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transaction Signature: ${tx}`);
  });

  it("Provide Liquidity", async () => {

    let liquidityProviderLpMintAtaAccount = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      provider.wallet.payer,
      lpMint,
      provider.wallet.publicKey
    );

    liquidityProviderLpMintAta = liquidityProviderLpMintAtaAccount.address;

    await mintTo(
      provider.connection,
      provider.wallet.payer,
      mintA,
      liquiditProviderAta,
      provider.wallet.publicKey,
      500 
    );

    let amount = new anchor.BN(100);

    const tx = await program.methods.provideLiquidity(amount, POOL_ID).accountsPartial({
      liquidityProvider: provider.wallet.publicKey,
      authority:provider.wallet.publicKey,
      providingMint: mintA,
      multiAssetPoolAccount,
      lpMint,
      tokenVault: tokenVaultA,
      liquidityProviderAccountInfo,
      providerAta: liquiditProviderAta,
      providerLpMintAta: liquidityProviderLpMintAta,
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_PROGRAM_ID
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transction Signature: ${tx}`);
  });

  it("Provide Liquidity For Token B", async () => {
     await mintTo(
      provider.connection,
      provider.wallet.payer,
      mintB,
      liquidityProviderAtaTokenB,
      provider.wallet.publicKey,
      500 
    );

    let amount = new anchor.BN(100);

    const tx = await program.methods.provideLiquidity(amount, POOL_ID).accountsPartial({
      liquidityProvider: provider.wallet.publicKey,
      authority:provider.wallet.publicKey,
      providingMint: mintB,
      multiAssetPoolAccount,
      lpMint,
      tokenVault: tokenVaultB,
      liquidityProviderAccountInfo,
      providerAta: liquidityProviderAtaTokenB,
      providerLpMintAta: liquidityProviderLpMintAta,
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_PROGRAM_ID
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transction Signature: ${tx}`);
  });

  it("Provide Liquidity For Token C", async () => {
     await mintTo(
      provider.connection,
      provider.wallet.payer,
      mintC,
      liquidityProviderAtaTokenC,
      provider.wallet.publicKey,
      500 
    );

    let amount = new anchor.BN(100);

    const tx = await program.methods.provideLiquidity(amount, POOL_ID).accountsPartial({
      liquidityProvider: provider.wallet.publicKey,
      authority:provider.wallet.publicKey,
      providingMint: mintC,
      multiAssetPoolAccount,
      lpMint,
      tokenVault: tokenVaultC,
      liquidityProviderAccountInfo,
      providerAta: liquidityProviderAtaTokenC,
      providerLpMintAta: liquidityProviderLpMintAta,
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_PROGRAM_ID
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transction Signature: ${tx}`);
  });

  it("Provide Liquidity For Token D", async () => {
     await mintTo(
      provider.connection,
      provider.wallet.payer,
      mintD,
      liquidityProviderAtaTokenD,
      provider.wallet.publicKey,
      500 
    );

    let amount = new anchor.BN(300);

    const tx = await program.methods.provideLiquidity(amount, POOL_ID).accountsPartial({
      liquidityProvider: provider.wallet.publicKey,
      authority:provider.wallet.publicKey,
      providingMint: mintD,
      multiAssetPoolAccount,
      lpMint,
      tokenVault: tokenVaultD,
      liquidityProviderAccountInfo,
      providerAta: liquidityProviderAtaTokenD,
      providerLpMintAta: liquidityProviderLpMintAta,
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_PROGRAM_ID
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transction Signature: ${tx}`);
  });

  it("Initialize swap", async () => {
    let givingAmount = new anchor.BN(100);
    let wantedAmount = new anchor.BN(100);

    const tx = await program.methods.initializeSwap(POOL_ID, givingAmount, wantedAmount).accountsPartial({
      user: provider.wallet.publicKey,
      admin: provider.wallet.publicKey,
      providingMint: mintA,
      wantedMint: mintB,
      multiAssetPoolAccount,
      swapInfoAccount: swapAccountInfo,
      swapFeesVault: swapVaultFee,
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transaction Signature: ${tx}`);
  });

  it("Process Swap", async () => {

    await mintTo(
      provider.connection,
      provider.wallet.payer,
      mintA,
      providerProvidingMintAta,
      provider.wallet.publicKey,
      500
    );

    const tx = await program.methods.swapTokens(POOL_ID).accountsPartial({
      user: provider.wallet.publicKey,
      admin: provider.wallet.publicKey,
      providingMint: mintA,
      wantedMint: mintB,
      multiAssetPoolAccount,
      swapInfoAccount: swapAccountInfo,
      swapFeesVault: swapVaultFee,
      tokenVaultA,
      tokenVaultB,
      providerProvidingMintAta,
      providerWantedMintAta,
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_PROGRAM_ID,
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transction Signature: ${tx}`);
  });

  it("Initialize Pool Price", async () => {
    const pyhtPriceFeeds = [
      priceFeedA,
      priceFeedB,
      priceFeedC,
      priceFeedD,
    ]
    const tx = await program.methods.initializePoolPriceInfo(POOL_ID, pyhtPriceFeeds).accountsPartial({
      admin: provider.wallet.publicKey,
      multiAssetPoolAccount,
      poolPriceInfo: poolPriceInfoAccount,
      systemProgram: SystemProgram.programId,
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transction Signature: ${tx}`);
  });

  it("Fetch Pool Prices", async () => {
    const tx = await program.methods.fetchPoolPrices(POOL_ID).accountsPartial({
      user: provider.wallet.publicKey,
      authority: provider.wallet.publicKey,
      multiAssetPoolAccount,
      poolPriceInfo: poolPriceInfoAccount,
      lpMint,
      pythPriceFeedA: priceFeedA,
      pythPriceFeedB: priceFeedB,
      pythPriceFeedC: priceFeedC,
      pythPriceFeedD: priceFeedD,
      tokenVaultA,
      tokenVaultB,
      tokenVaultC,
      tokenVaultD,
      systemProgram: SystemProgram.programId
    }).signers([provider.wallet.payer]).rpc();

    console.log(`Transaction Signature: ${tx}`);
  })
});
