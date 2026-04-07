# MVP Scope

## Product Statement

Build a working system that lets an NGO issue a medicine or nutrition voucher, send it to a beneficiary, redeem it at an approved merchant, and show the full lifecycle in a reporting dashboard.

## Primary Persona

`Program manager at a small NGO`

They need:

- simple campaign setup
- predictable redemption controls
- clear donor reporting
- low training overhead for field operators and merchants

## Target Demo Scenario

`Monthly medicine assistance for 100 beneficiaries through 3 pharmacies.`

## In Scope

### Campaign Setup

- NGO login
- Create campaign
- Select campaign type: cash or restricted voucher
- Fund campaign with devnet USDC

### Beneficiary Issuance

- CSV upload
- Beneficiary hash generation
- Entitlement issuance
- SMS or QR claim delivery

### Merchant Operations

- Merchant approval
- Merchant session login
- QR scan or code entry
- Redemption success and failure states

### Settlement and Reporting

- On-chain redemption record
- Treasury balance view
- Redemption timeline
- Basic donor export

## Out of Scope

- fiat off-ramp execution in production
- stablecoin swap routing
- non-custodial recipient wallets
- multi-currency treasury
- NGO marketplace
- dynamic fraud scoring
- biometric identity
- SKU-level catalog enforcement

## MVP Acceptance Criteria

- NGO can create and fund a campaign in under 5 minutes.
- CSV upload for 100 beneficiaries completes successfully.
- Merchant can redeem a valid claim in under 15 seconds.
- Double redemption is blocked.
- Donor dashboard shows:
  - total funded
  - total redeemed
  - unredeemed balance
  - per-merchant totals
- Demo works on Solana devnet.

## User Stories

### NGO Program Manager

- As an NGO manager, I can create a restricted voucher campaign.
- As an NGO manager, I can upload beneficiary records without exposing them on-chain.
- As an NGO manager, I can approve specific merchants for redemption.
- As an NGO manager, I can see which vouchers were redeemed and where.

### Merchant

- As a merchant, I can verify whether a code is valid before accepting it.
- As a merchant, I can redeem the code and get a clear confirmation state.
- As a merchant, I can see my redemption history.

### Recipient

- As a recipient, I can receive a code via SMS.
- As a recipient, I can present the code without downloading a wallet.
- As a recipient, I can know whether my voucher has been used.

## MVP Milestones

### Milestone 1

- workspace setup
- database schema
- Solana program skeleton
- portal shell

### Milestone 2

- campaign creation
- merchant approval
- beneficiary upload
- claim generation

### Milestone 3

- merchant redemption flow
- on-chain settlement path
- dashboard reporting

### Milestone 4

- demo polish
- seeded test data
- fallback walkthrough for low-connectivity mode

## Demo Script

1. NGO logs into the portal.
2. NGO creates "Clinic medicine support - April".
3. NGO uploads beneficiaries.
4. NGO funds the campaign treasury.
5. Recipient receives an SMS code.
6. Merchant opens the app and scans or enters the code.
7. Merchant redeems the voucher.
8. Dashboard updates immediately with the redemption receipt.

## Success Metrics

- 1 end-to-end campaign demo
- 1 successful redemption
- 1 blocked duplicate redemption
- 1 downloadable donor report

## Post-Hackathon Expansion

- live payout/off-ramp integration
- merchant category controls
- role-based field operations
- offline-first claim verification
- enterprise audit exports
