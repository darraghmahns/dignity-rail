import {
  boolean,
  integer,
  pgTable,
  text,
  timestamp,
  uuid,
  varchar
} from "drizzle-orm/pg-core";

export const organizations = pgTable("organizations", {
  id: uuid("id").defaultRandom().primaryKey(),
  name: varchar("name", { length: 120 }).notNull(),
  slug: varchar("slug", { length: 80 }).notNull(),
  createdAt: timestamp("created_at", { withTimezone: true }).defaultNow().notNull()
});

export const campaigns = pgTable("campaigns", {
  id: uuid("id").defaultRandom().primaryKey(),
  organizationId: uuid("organization_id").notNull(),
  name: varchar("name", { length: 120 }).notNull(),
  type: varchar("type", { length: 24 }).notNull(),
  status: varchar("status", { length: 24 }).notNull(),
  settlementMint: text("settlement_mint").notNull(),
  onchainCampaignAddress: text("onchain_campaign_address"),
  budgetMinor: integer("budget_minor").notNull(),
  createdAt: timestamp("created_at", { withTimezone: true }).defaultNow().notNull()
});

export const beneficiaries = pgTable("beneficiaries", {
  id: uuid("id").defaultRandom().primaryKey(),
  campaignId: uuid("campaign_id").notNull(),
  displayName: varchar("display_name", { length: 120 }).notNull(),
  phoneNumber: varchar("phone_number", { length: 32 }),
  externalReference: varchar("external_reference", { length: 64 }),
  createdAt: timestamp("created_at", { withTimezone: true }).defaultNow().notNull()
});

export const beneficiaryHashes = pgTable("beneficiary_hashes", {
  id: uuid("id").defaultRandom().primaryKey(),
  beneficiaryId: uuid("beneficiary_id").notNull(),
  campaignId: uuid("campaign_id").notNull(),
  hashHex: varchar("hash_hex", { length: 64 }).notNull(),
  saltVersion: integer("salt_version").notNull()
});

export const entitlements = pgTable("entitlements", {
  id: uuid("id").defaultRandom().primaryKey(),
  campaignId: uuid("campaign_id").notNull(),
  beneficiaryHashId: uuid("beneficiary_hash_id").notNull(),
  claimCode: varchar("claim_code", { length: 64 }).notNull(),
  amountMinor: integer("amount_minor").notNull(),
  expiresAt: timestamp("expires_at", { withTimezone: true }).notNull(),
  redeemed: boolean("redeemed").default(false).notNull()
});

export const merchants = pgTable("merchants", {
  id: uuid("id").defaultRandom().primaryKey(),
  campaignId: uuid("campaign_id").notNull(),
  displayName: varchar("display_name", { length: 120 }).notNull(),
  payoutAddress: text("payout_address").notNull(),
  status: varchar("status", { length: 24 }).notNull(),
  createdAt: timestamp("created_at", { withTimezone: true }).defaultNow().notNull()
});

export const redemptionReceipts = pgTable("redemption_receipts", {
  id: uuid("id").defaultRandom().primaryKey(),
  entitlementId: uuid("entitlement_id").notNull(),
  merchantId: uuid("merchant_id").notNull(),
  amountMinor: integer("amount_minor").notNull(),
  onchainRedemptionAddress: text("onchain_redemption_address"),
  signature: text("signature"),
  createdAt: timestamp("created_at", { withTimezone: true }).defaultNow().notNull()
});

