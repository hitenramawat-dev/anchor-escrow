import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { Escrowcontract } from "../target/types/escrowcontract";
import {LiteSVM} from "litesvm";
import { Keypair, LAMPORTS_PER_SOL, PublicKey } from "@solana/web3.js";

describe("escrowcontract", () => {
  // Configure the client to use the local cluster.


  let svm:LiteSVM;
  //let svm = new LiteSVM();
  let program:Program<Escrowcontract>;
 // anchor.setProvider(anchor.AnchorProvider.env());
  let provider:anchor.AnchorProvider;
 // const program = anchor.workspace.escrowcontract as Program<Escrowcontract>;


 let maker:Keypair;
 let taker:Keypair;
 let mintA:Keypair;
 let mintB:Keypair;
 let mintAuthority:Keypair;


//ata accounts
 let makerAtaA:PublicKey;
 let makerAtaB:PublicKey;
 let takerAtaA:PublicKey;
 let takerAtaB:PublicKey;
 let escrowAta:PublicKey;

  // PDA
  let escrowPda:PublicKey;
  let escrowBump:number;


  const MINT_A_AMOUNT = new BN(1000 * 10**9); 
  const MINT_B_AMOUNT = new BN(500 * 10**9);  
  const INITIAL_MINT_AMOUNT = new BN(10000 * 10**9);


  beforeEach(async () => {
    svm:new LiteSVM();

    maker = new Keypair();
    taker = new Keypair();
    mintA = new Keypair();
    mintB = new Keypair();
    mintAuthority = new Keypair();


    await svm.airdrop(maker.publicKey,BigInt(10 * LAMPORTS_PER_SOL));
    await svm.airdrop(taker.publicKey,BigInt(10 * LAMPORTS_PER_SOL));
    await svm.airdrop(mintAuthority.publicKey,BigInt(10 * LAMPORTS_PER_SOL))

    provider = new anchor.AnchorProvider(svm,{ commitment: 'confirmed' });
    anchor.setProvider(provider);


    const programId = new PublicKey('YOUR_PROGRAM_ID_HERE');
    program = anchor.workspace.escrowcontract as Program<Escrowcontract>;
    
    [escrowPda, escrowBump] = PublicKey.findProgramAddressSync(
      [
        Buffer.from('escrow-info'),
        maker.publicKey.toBuffer(),
        mintA.publicKey.toBuffer()
      ],
      program.programId
    );

  })


  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.makeOffer({}).accounts({}).rpc();

    console.log("Your transaction signature", tx);
  });

});


// NFT-vault 

// Token-SOl-vault

// marketplace 
// governance 

// Amm
