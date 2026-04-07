# Dignity Rail

Open-source aid and voucher infrastructure for small NGOs on Solana.

This repository is scoped for a Frontier hackathon MVP:

- NGOs create essential-aid campaigns funded in USDC.
- Recipients receive claimable entitlements over SMS, WhatsApp, or QR.
- Approved merchants redeem vouchers through a mobile-first app.
- Redemptions are settled on Solana and exposed through donor-grade reporting.

## What This Repo Contains

- [Architecture](./docs/architecture.md)
- [MVP Scope](./docs/mvp.md)
- [Development Plan](./docs/development-plan.md)
- [Repo Structure](./docs/repo-structure.md)

## Product Wedge

The first shipping wedge is not "all nonprofit payments."
It is:

`medicine and nutrition vouchers for small NGOs that need simple issuance, merchant redemption, and auditable settlement.`

## Design Principles

1. Keep recipient UX simple enough for low-connectivity environments.
2. Keep recipient identity private by default.
3. Put funds movement and redemption attestations on-chain.
4. Keep campaign operations, messaging, and reporting off-chain.
5. Compose existing payout rails instead of rebuilding them.

## MVP Stack

- `apps/ngo-portal`: campaign setup, beneficiary upload, reporting
- `apps/merchant-app`: QR/code redemption app
- `apps/recipient-web`: claim status and support screens
- `services/api`: core business API
- `services/worker`: messaging, reconciliation, settlement jobs
- `packages/contracts`: Anchor program for campaign treasury + redemptions
- `packages/sdk`: TypeScript Solana client
- `packages/database`: schema and migrations
- `packages/shared`: shared types, validation, config

## Build Rules

- On-chain:
  - campaign treasury
  - merchant allowlists
  - redemption settlement records
- Off-chain:
  - recipient PII
  - messaging state
  - case-management notes
  - analytics and audit views

## Notes

- Do not make confidential transfers a hard dependency for MVP. Solana's confidential transfer feature is still not safe to assume for mainnet launch.
- Start with a single-country pilot and a single voucher category.
