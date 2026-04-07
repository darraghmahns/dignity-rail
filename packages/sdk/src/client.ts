import { AnchorProvider, Program } from "@coral-xyz/anchor";
import { Connection, PublicKey } from "@solana/web3.js";
import { PROGRAM_ID, deriveCampaignPda, deriveMerchantPda } from "./pdas";

export interface DignityRailClientOptions {
  rpcUrl: string;
  provider?: AnchorProvider;
}

export class DignityRailClient {
  readonly connection: Connection;
  readonly provider?: AnchorProvider;
  readonly programId: PublicKey;

  constructor(options: DignityRailClientOptions) {
    this.connection = new Connection(options.rpcUrl, "confirmed");
    this.provider = options.provider;
    this.programId = PROGRAM_ID;
  }

  getProgram(idl: unknown) {
    if (!this.provider) {
      throw new Error("Anchor provider required to construct Program");
    }

    return new Program(idl as never, this.programId, this.provider);
  }

  deriveCampaign(seed: string) {
    return deriveCampaignPda(seed);
  }

  deriveMerchant(campaign: PublicKey, merchant: PublicKey) {
    return deriveMerchantPda(campaign, merchant);
  }
}

