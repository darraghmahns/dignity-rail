import { z } from "zod";
import { campaignStatuses, campaignTypes, merchantStatuses } from "./policies";

export const campaignInputSchema = z.object({
  name: z.string().min(3).max(120),
  type: z.enum(campaignTypes),
  budgetMinor: z.number().int().positive(),
  settlementMint: z.string().min(20),
  entitlementExpiryTs: z.number().int().positive()
});

export const campaignRecordSchema = campaignInputSchema.extend({
  id: z.string().uuid(),
  status: z.enum(campaignStatuses),
  createdAt: z.string().datetime()
});

export const merchantRecordSchema = z.object({
  id: z.string().uuid(),
  campaignId: z.string().uuid(),
  displayName: z.string().min(2),
  payoutAddress: z.string().min(20),
  status: z.enum(merchantStatuses)
});

export const redemptionRequestSchema = z.object({
  claimCode: z.string().min(6).max(64),
  merchantId: z.string().uuid(),
  amountMinor: z.number().int().positive()
});

export type CampaignInput = z.infer<typeof campaignInputSchema>;
export type CampaignRecord = z.infer<typeof campaignRecordSchema>;
export type MerchantRecord = z.infer<typeof merchantRecordSchema>;
export type RedemptionRequest = z.infer<typeof redemptionRequestSchema>;

