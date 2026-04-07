# Worker Service

Background processing and provider integrations.

## Responsibilities

- send SMS or WhatsApp notifications
- retry failed deliveries
- poll settlement state
- reconcile payout provider callbacks
- generate daily NGO summaries

## Queues

- `claim-delivery`
- `redemption-reconciliation`
- `settlement-sync`
- `report-export`
