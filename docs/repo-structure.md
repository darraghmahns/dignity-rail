# Repo Structure

## Workspace Layout

```text
frontier-hackathon/
├── apps/
│   ├── ngo-portal/
│   ├── merchant-app/
│   └── recipient-web/
├── docs/
│   ├── architecture.md
│   ├── mvp.md
│   └── repo-structure.md
├── packages/
│   ├── contracts/
│   ├── database/
│   ├── sdk/
│   └── shared/
├── services/
│   ├── api/
│   └── worker/
├── .env.example
├── .gitignore
├── package.json
└── pnpm-workspace.yaml
```

## Responsibilities

### `apps/ngo-portal`

- NGO authentication
- campaign setup
- beneficiary upload
- merchant approval
- reporting and exports

### `apps/merchant-app`

- merchant login
- QR scanning
- manual code entry
- redemption confirmation
- settlement history

### `apps/recipient-web`

- claim lookup
- support page
- voucher status

### `services/api`

- business logic
- RBAC
- entitlement issuance
- redemption verification
- reporting read models
- Solana transaction orchestration

### `services/worker`

- messaging dispatch
- retry queues
- reconciliation jobs
- provider callbacks

### `packages/contracts`

- Anchor program
- IDL
- program tests

### `packages/sdk`

- typed client for on-chain interactions
- helper methods for campaign and redemption actions

### `packages/database`

- schema
- migrations
- seeds

### `packages/shared`

- zod schemas
- DTOs
- env parsing
- constants and policy enums

## Recommended Build Order

1. `packages/shared`
2. `packages/database`
3. `packages/contracts`
4. `services/api`
5. `apps/ngo-portal`
6. `apps/merchant-app`
7. `apps/recipient-web`
8. `services/worker`

## Why This Shape

- It separates product surfaces by user type.
- It keeps on-chain code isolated from dashboard code.
- It makes it easy to replace payout or messaging providers later.
- It keeps the hackathon scope small enough to ship.
