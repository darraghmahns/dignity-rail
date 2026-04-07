# Architecture

## Goals

- Let a small NGO create and fund an aid campaign in minutes.
- Let a recipient redeem assistance with minimal technical friction.
- Let a merchant verify and redeem a voucher in under 15 seconds.
- Let donors and operators audit campaign balances and redemptions.

## Non-Goals For MVP

- Full self-custody wallet UX for recipients
- Multi-country compliance engine
- General-purpose remittance platform
- Mainnet-scale confidential payment rails

## System Overview

```mermaid
flowchart LR
  NGO[NGO Portal]
  Merchant[Merchant App]
  Recipient[Recipient Web or SMS]
  API[Core API]
  Worker[Worker and Integrations]
  DB[(Postgres)]
  Queue[(Redis Queue)]
  Solana[Solana Program]
  SMS[SMS or WhatsApp Provider]
  Rails[Off-ramp and Merchant Rails]

  NGO --> API
  Merchant --> API
  Recipient --> API
  API --> DB
  API --> Solana
  API --> Queue
  Queue --> Worker
  Worker --> SMS
  Worker --> Rails
  Worker --> DB
  Worker --> Solana
```

## Core Components

### 1. NGO Portal

Purpose:

- Create campaigns
- Upload beneficiaries
- Approve merchants
- Fund treasury
- Monitor redemption and reconciliation

Suggested stack:

- Next.js
- TypeScript
- App Router
- Server actions for internal admin flows

### 2. Merchant App

Purpose:

- Scan QR or enter claim code
- Verify voucher validity
- Redeem voucher
- View settlement state

Suggested stack:

- Next.js PWA or Expo web-first shell
- Offline-friendly local cache for merchant session
- Camera-based QR scanning

### 3. Recipient Web

Purpose:

- Lightweight claim lookup
- Support link
- Campaign status screen

MVP note:

- The recipient should not need a wallet.
- SMS-delivered codes or QR links are enough.

### 4. Core API

Purpose:

- Authentication and RBAC
- Campaign state
- Beneficiary registry
- Entitlement issuance
- Merchant verification
- Redemption orchestration
- Audit projection for dashboards

Suggested stack:

- Fastify or Hono
- TypeScript
- Drizzle or Prisma over Postgres

### 5. Worker and Integrations

Purpose:

- Send claim messages
- Retry failed notifications
- Reconcile merchant settlements
- Poll Solana transaction state
- Trigger payout/off-ramp actions

Suggested stack:

- Node worker
- BullMQ or equivalent queue

### 6. Solana Program

Purpose:

- Hold campaign treasury
- Persist campaign and merchant authorization state
- Persist redemption records
- Prevent double redemption

Suggested stack:

- Anchor
- SPL Token / Token-2022 where useful

## On-Chain vs Off-Chain Split

### On-Chain

- Campaign account
- Campaign treasury vault
- Merchant allowlist accounts
- Redemption receipt accounts
- Settlement and treasury events

### Off-Chain

- Beneficiary PII
- Hashed beneficiary mappings
- Claim codes and delivery state
- NGO operator sessions
- Merchant device sessions
- Reporting views and search indexes

Why:

- Recipient privacy should not depend on public-chain storage hygiene.
- Campaign economics and redemption finality should still be auditable.

## Recommended Program Model

Use a single Anchor program named `dignity-rail`.

### Accounts

- `Campaign`
  - campaign id
  - NGO authority
  - settlement mint
  - treasury vault
  - status
  - redemption policy
- `Merchant`
  - campaign id
  - merchant authority
  - payout destination
  - status
- `EntitlementRoot`
  - campaign id
  - merkle root or signed issuance batch metadata
  - expiry window
- `Redemption`
  - entitlement hash
  - merchant
  - redeemed amount
  - timestamp

### Instructions

- `create_campaign`
- `fund_campaign`
- `approve_merchant`
- `freeze_merchant`
- `register_entitlement_root`
- `redeem_entitlement`
- `refund_expired_balance`
- `close_campaign`

## Why Merkle or Signed Entitlements

Do not store recipient-level PII or all individual vouchers on-chain in MVP.

Use:

- off-chain entitlement issuance
- signed claim payloads
- optional merkle proof verification on redemption

This keeps the user flow fast and the chain footprint small.

## Identity Model

- Store beneficiary identity off-chain.
- Normalize phone number or NGO reference id.
- Hash the canonical identifier with a campaign-specific salt.
- Use the hash as the public redemption subject.

This gives:

- duplicate-claim resistance
- minimal disclosure
- campaign-level unlinkability

## Redemption Flow

1. NGO creates campaign and funds treasury vault.
2. NGO imports beneficiaries and issues entitlements off-chain.
3. Worker sends claim messages with a short code or QR link.
4. Recipient arrives at approved merchant.
5. Merchant app verifies claim with API.
6. API checks expiry, remaining balance, merchant rules, and duplicate use.
7. API submits `redeem_entitlement` or signs a relay request.
8. Solana program records redemption and treasury movement.
9. API updates dashboard projections.

## Restriction Model

MVP should support two campaign modes:

- `cash`
  - merchant can redeem any amount up to allocation
- `restricted`
  - merchant must belong to an approved category or allowlist

Do not attempt SKU-level restrictions in the first version.

## Data Model

Core relational tables:

- `organizations`
- `users`
- `campaigns`
- `campaign_wallets`
- `beneficiaries`
- `beneficiary_hashes`
- `entitlement_batches`
- `entitlements`
- `merchants`
- `merchant_locations`
- `redemption_attempts`
- `redemption_receipts`
- `message_deliveries`
- `settlement_runs`

## Security Requirements

- Never store raw recipient secrets in QR payloads.
- Claim codes must be short-lived or one-time use.
- Merchant redemptions require authenticated device sessions.
- Admin funding and treasury actions require multisig or at least dual approval outside MVP.
- Audit all manual overrides.

## Privacy Requirements

- PII lives off-chain only.
- Recipient-facing screens should reveal the minimum needed to complete redemption.
- Dashboard exports should default to aggregate reporting.

## External Integrations

Keep these behind provider interfaces:

- `MessagingProvider`
  - Twilio
  - WhatsApp vendor
- `PayoutProvider`
  - Circle
  - Yellow Card
  - Kotani Pay
- `GoodsProvider`
  - Bando
  - Bitrefill

## Deployment Shape

- Frontend apps on Vercel
- API and worker on Fly.io, Railway, or Render
- Managed Postgres
- Managed Redis
- Solana devnet for hackathon demo

## Technical Tradeoffs

- Use off-chain entitlement issuance in MVP instead of full on-chain voucher minting.
- Use merchant allowlists instead of general merchant discovery.
- Use API relay for redemption if merchant wallets create too much UX friction.

## Future Extensions

- recipient self-custody mode
- Token-2022 policy controls
- zero-knowledge eligibility proofs
- donor-specific reporting views
- country-specific compliance adapters
