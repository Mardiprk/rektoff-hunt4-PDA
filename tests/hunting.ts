import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Hunting } from "../target/types/hunting";

describe("hunting", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.hunting as Program<Hunting>;
  const authority = provider.wallet.publicKey;
  let userProfilePda: anchor.web3.PublicKey;
  const userName = "prakash";

  it("Init profile!", async () => {
    
    [userProfilePda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("profile"),
        authority.toBuffer(),
        Buffer.from(userName)
      ],
      program.programId
    );

    const tx = await program.methods.initializeProfile(userName).accounts({
      userProfile: userProfilePda,
      authority: authority,
      systemProgram: anchor.web3.SystemProgram.programId,
    }).rpc();

    console.log(`https://solscan.io/tx/${tx}?cluster=devnet`);
  });

  

  it("Listing an NFT", async () => {
    const nftMint = anchor.web3.Keypair.generate().publicKey;
    const price = new anchor.BN(1000000000)    ;

    const tx = await program.methods.listNft(price, nftMint).accounts({
      userProfile: userProfilePda,
      authority: authority,
      systemProgram: anchor.web3.SystemProgram.programId,
    }).rpc();

    console.log(`https://solscan.io/tx/${tx}?cluster=devnet`);
  });

  it("Transfer authority", async () => {
    const newAuthority = anchor.web3.Keypair.generate();

    const tx = await program.methods.updateProfileAuthority().accounts({
      userProfile: userProfilePda,
      newAuthority: newAuthority.publicKey,
      systemProgram: anchor.web3.SystemProgram.programId,
    }).rpc();

    console.log(`https://solscan.io/tx/${tx}?cluster=devnet`);

  });
});
