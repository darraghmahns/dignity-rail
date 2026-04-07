export const campaignTypes = ["cash", "restricted"] as const;
export type CampaignType = (typeof campaignTypes)[number];

export const campaignStatuses = [
  "draft",
  "funded",
  "active",
  "paused",
  "closed"
] as const;
export type CampaignStatus = (typeof campaignStatuses)[number];

export const merchantStatuses = ["pending", "approved", "frozen"] as const;
export type MerchantStatus = (typeof merchantStatuses)[number];

export const claimDeliveryChannels = ["sms", "whatsapp", "qr_link"] as const;
export type ClaimDeliveryChannel = (typeof claimDeliveryChannels)[number];

