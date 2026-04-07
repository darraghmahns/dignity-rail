# Development Plan

## Planning Assumptions

- Current date: `2026-04-07`
- Assumed Frontier submission deadline: `2026-05-11`
- Available time: about 5 weeks
- Team shape for default plan: `1 full-stack builder`
- Product wedge: `restricted medicine or nutrition vouchers for a single NGO campaign`

If you have 2-3 builders, the same plan works with parallelization notes in the team section below.

## Delivery Strategy

Ship the product in layers:

1. `Prove the redemption loop`
2. `Add campaign and beneficiary operations`
3. `Add reporting and polish`
4. `Only then add integrations or stretch features`

The build should optimize for demo reliability, not surface area.

## Critical Path

These items block the demo and should be built in this order:

1. Shared types and environment config
2. Database schema and seed data
3. Solana program skeleton and local/devnet funding flow
4. API modules for campaigns, beneficiaries, merchants, redemptions
5. NGO portal campaign flow
6. Merchant redemption flow
7. Reporting dashboard
8. Messaging worker and demo polish

## P0, P1, P2 Backlog

### P0: Must Exist For Submission

- monorepo scaffold with app and service boundaries
- shared validation and config package
- Postgres schema and seed data
- Anchor program with:
  - `create_campaign`
  - `fund_campaign`
  - `approve_merchant`
  - `register_entitlement_root`
  - `redeem_entitlement`
- API endpoints for:
  - auth stub or demo auth
  - campaigns
  - beneficiaries upload
  - merchants
  - redemptions
  - reports
- NGO portal:
  - create campaign
  - upload beneficiaries
  - approve merchants
  - view redemptions
- merchant app:
  - login
  - scan or enter code
  - redeem
  - success and failure states
- worker:
  - generate claim links or codes
  - send or simulate SMS delivery
- devnet demo with seeded data

### P1: Strongly Recommended

- QR scanner in merchant app
- CSV validation with row-level errors
- donor export CSV
- replay-safe redemption idempotency
- on-chain receipt links in dashboard
- merchant settlement history
- demo-mode messaging fallback if SMS is unavailable

### P2: Stretch

- WhatsApp integration
- payout provider integration
- Bando or Bitrefill fulfillment integration
- merchant category restrictions
- offline redemption sync
- zero-knowledge or confidential transfer experiments

## Weekly Plan

## Week 1: Foundations

Dates:

- `2026-04-07` to `2026-04-13`

Goal:

- Make the repo runnable and define the contracts between packages.

Tasks:

- Initialize workspace tooling:
  - pnpm
  - TypeScript base config
  - lint and format config
- Scaffold all packages and apps
- Build `packages/shared`
  - env schema
  - enums
  - DTOs
  - zod validators
- Build `packages/database`
  - schema
  - migrations
  - seed script
- Define Solana account model in `packages/contracts`
- Create API skeleton with route modules
- Decide demo auth approach
  - recommended: simple magic-link or seeded credentials

Exit criteria:

- apps and services boot locally
- database schema exists
- shared types compile
- Anchor workspace is initialized

## Week 2: On-Chain and API Core

Dates:

- `2026-04-14` to `2026-04-20`

Goal:

- Get campaigns and merchant authorization working end-to-end.

Tasks:

- Implement Anchor instructions:
  - `create_campaign`
  - `fund_campaign`
  - `approve_merchant`
  - `register_entitlement_root`
- Add contract tests
- Build `packages/sdk`
  - PDA helpers
  - instruction wrappers
  - transaction confirmation helpers
- Implement API modules:
  - organizations
  - campaigns
  - merchants
  - treasury sync
- Start NGO portal screens:
  - campaigns list
  - create campaign
  - campaign detail
  - merchants tab

Exit criteria:

- seeded NGO can create a campaign
- campaign can be funded on devnet
- merchant can be approved
- dashboard can read campaign state

## Week 3: Beneficiaries and Redemption

Dates:

- `2026-04-21` to `2026-04-27`

Goal:

- Complete the actual aid issuance and redemption loop.

Tasks:

- Implement beneficiary ingestion:
  - CSV upload
  - canonicalization
  - salted hashing
  - entitlement creation
- Implement claim format
  - signed payload or merkle proof path
  - one-time code and expiry logic
- Implement worker jobs:
  - claim generation
  - message dispatch
- Build merchant app:
  - login
  - code entry
  - QR scanning
  - redeem action
- Implement API redemption path:
  - validate entitlement
  - validate merchant
  - prevent duplicate use
  - write redemption record
  - submit on-chain transaction

Exit criteria:

- a seeded beneficiary can receive a claim
- merchant can redeem it successfully
- second redemption attempt is blocked

## Week 4: Reporting and Demo Hardening

Dates:

- `2026-04-28` to `2026-05-04`

Goal:

- Make the NGO and donor view trustworthy and demoable.

Tasks:

- Build reporting read models
- Add NGO portal reporting pages:
  - funded
  - redeemed
  - remaining
  - per-merchant totals
- Add export flow
- Add transaction history and explorer links
- Seed realistic demo data:
  - 1 campaign
  - 100 beneficiaries
  - 3 merchants
  - 10-20 redemptions
- Add error states and operator recovery flows

Exit criteria:

- dashboard updates after redemption
- report export works
- seeded walkthrough is stable

## Week 5: Polish and Submission

Dates:

- `2026-05-05` to `2026-05-11`

Goal:

- Freeze scope and optimize for reliability, pitch clarity, and demo speed.

Tasks:

- tighten UI for NGO and merchant flows
- add loading and failure states
- create demo script and backup demo script
- record walkthrough
- write architecture and submission copy
- run smoke tests on fresh environment
- remove unfinished features from visible UI

Exit criteria:

- full demo works from clean seed
- backup screenshots and fallback flow exist
- submission assets are ready

## Workstream Breakdown

## 1. Smart Contracts

Owner:

- primary builder early in the project

Tasks:

- define accounts
- build instructions
- add Anchor tests
- emit events for reporting

Risk:

- overbuilding policy logic on-chain

Rule:

- keep recipient-specific state off-chain in MVP

## 2. API and Database

Tasks:

- model campaigns, beneficiaries, entitlements, merchants, redemptions
- implement idempotent redemption path
- expose reporting endpoints

Risk:

- mixing operational writes with reporting queries too early

Rule:

- create separate report projections once redemption is stable

## 3. NGO Portal

Tasks:

- campaign creation
- beneficiary upload
- merchant approval
- reports

Risk:

- wasting time on polish before the redemption loop is stable

Rule:

- ugly but working is acceptable until Week 4

## 4. Merchant App

Tasks:

- merchant authentication
- QR or code input
- redeem and confirmation state

Risk:

- too much offline logic too early

Rule:

- online-first MVP, offline as fallback demo narrative only

## 5. Messaging Worker

Tasks:

- claim delivery jobs
- retries
- send simulation fallback

Risk:

- SMS provider delay or bad sandbox limits

Rule:

- always support a generated claim link inside the NGO portal for demo backup

## Suggested Ticket Order

Build these in order:

1. workspace scaffold
2. shared env and type package
3. database schema and seeds
4. Anchor campaign + merchant accounts
5. API campaign endpoints
6. NGO campaign creation page
7. entitlement generation pipeline
8. merchant redemption endpoint
9. merchant app redemption screen
10. on-chain receipt confirmation
11. NGO reporting page
12. message delivery worker
13. export and polish

## Solo Builder Daily Cadence

Use one primary output per day:

- `Mon`: contracts or schema
- `Tue`: API module
- `Wed`: frontend flow
- `Thu`: integration and testing
- `Fri`: polish and cleanup
- `Sat`: demo-path validation
- `Sun`: rest or bug-only day

Daily rule:

- start by validating yesterday's flow
- end by leaving one working user-visible increment

## If You Have 2-3 Builders

### Builder 1

- `packages/contracts`
- `packages/sdk`
- Solana integration in API

### Builder 2

- `services/api`
- `packages/database`
- worker and provider integration

### Builder 3

- `apps/ngo-portal`
- `apps/merchant-app`
- `apps/recipient-web`

Integration rule:

- Builder 1 owns on-chain interfaces
- Builder 2 owns data contracts
- Builder 3 consumes only typed SDK and API contracts

## Testing Plan

### Automated

- Anchor instruction tests
- API integration tests for redemption path
- schema validation tests for CSV import

### Manual

- create campaign
- upload beneficiaries
- approve merchant
- deliver claim
- redeem valid code
- reject duplicate code
- verify dashboard totals

### Smoke Test Before Every Demo

1. seed database
2. fund devnet treasury
3. create campaign
4. redeem one seeded claim
5. verify dashboard updates

## Risk Register

### Risk: Contract complexity slips the schedule

Mitigation:

- keep voucher logic off-chain and settle only final redemptions on-chain

### Risk: SMS integration fails

Mitigation:

- render claim links and codes directly in NGO portal for demo fallback

### Risk: Merchant UX is too slow

Mitigation:

- support manual code entry before QR scanning is perfect

### Risk: Reporting diverges from on-chain state

Mitigation:

- treat chain state as source of truth for balances and redemptions

### Risk: Scope creep into remittances or donations

Mitigation:

- keep every sprint tied to the single demo scenario: medicine voucher redemption

## Definition of Done

The MVP is done when:

- one NGO can create a campaign
- one merchant can redeem a beneficiary claim
- one redemption writes an on-chain receipt
- one donor dashboard reflects the updated totals
- the team can demo the flow reliably from seeded data

Anything else is optional until after submission.
