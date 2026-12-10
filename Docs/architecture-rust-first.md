# EduPay Africa Stellar Rust-first architecture

## Foundation boundary

The existing `frontend/`, `backend/`, and `contracts/` directories are retained as legacy/reference material. They are not invoked by the new Cargo workspace or Compose skeleton. This Phase 1 foundation introduces no payment execution, migration of behavior, wallet custody, or claim that a transaction occurred.

## Runtime layout

```text
apps/web (React + TypeScript + Vite)
        │ browser UI, forms, routing, API calls, wallet signing only
        ▼
services/api (Axum) ──► crates/{auth, domain, database, payment_engine, stellar, qr, receipts, api_contracts}
        │
        └──► PostgreSQL
services/worker ──► crates/reconciliation and the same Rust boundaries
```

Rust owns authentication and authorization, domain rules, payment-intent lifecycle, persistence, Stellar verification, QR validation, receipt issuance, reconciliation, and background work. The browser never owns those rules and must never receive private keys.

## Stellar scope

Normal school-fee transfers use Stellar’s standard transaction flow. A future Soroban contract layer is separate from this workspace and is justified only by a specific product requirement; no normal transfer is forced into Soroban.

During development, `STELLAR_NETWORK=testnet` is explicit. The network passphrase and Horizon URL must match the selected network. No production network selection is implied by this foundation.

## Package responsibilities

- `domain`: durable business identifiers and lifecycle vocabulary.
- `auth`: identity and role boundary.
- `database`: PostgreSQL pool and migrations boundary.
- `payment_engine`: payment-lifecycle orchestration boundary; deliberately disabled in Phase 1.
- `stellar`: network configuration and future transaction-verification boundary, with no secret-key handling.
- `qr`: QR validation boundary.
- `receipts`: receipt model boundary.
- `reconciliation`: worker job vocabulary.
- `api_contracts`: stable HTTP payload types.
