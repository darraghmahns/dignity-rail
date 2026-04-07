import { PublicKey } from "@solana/web3.js";

export const PROGRAM_ID = new PublicKey(
  "Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkgMQhgWwq6R"
);

export function deriveCampaignPda(campaignSeed: string) {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("campaign"), Buffer.from(campaignSeed)],
    PROGRAM_ID
  );
}

export function deriveMerchantPda(campaign: PublicKey, merchant: PublicKey) {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("merchant"), campaign.toBuffer(), merchant.toBuffer()],
    PROGRAM_ID
  );
}

