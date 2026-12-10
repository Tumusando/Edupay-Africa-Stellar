# EduPay Africa — Stellar SCF demo

## The story

1. A school finance administrator signs in and creates an invoice for a learner.
2. The administrator creates a payment intent in USDC, with the school Stellar destination and a short expiry.
3. EduPay produces a signed QR payment request. A parent scans it with the EduPay web app or a compatible wallet flow; no account number has to be typed.
4. The parent signs the transaction locally in their wallet. EduPay never sees a private key.
5. In the next implementation phase, the worker verifies the submitted transaction against Stellar Testnet, amount, asset, destination, memo/reference, and expiry before marking it confirmed and issuing a receipt.

## Why this matters in Africa

- A reusable QR request reduces copied-account and wrong-amount errors at school offices.
- Stablecoin settlement can make cross-border fee payments faster and easier to audit than manual transfers.
- Schools have a clear invoice, payment-intent, and audit trail; parents retain wallet custody.
- The first demo stays on Stellar Testnet and does not represent an unverified transaction as paid.

## Demo setup

Set `DATABASE_URL`, `QR_SIGNING_KEY` (at least 32 random characters), and explicit Testnet Stellar variables in `.env`. Create the first platform administrator through the controlled deployment/bootstrap process, then use `POST /api/v1/roles` to assign institution roles. Do not expose the QR signing key to the browser.
