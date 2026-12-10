# EduPay Africa Stellar security baseline

- Do not collect, transmit, log, or persist user private keys. Browser wallets sign locally.
- No secrets belong in source control. `.env.example` contains placeholders only; local `.env` files remain ignored.
- Treat a submitted transaction reference as unverified until the Rust Stellar integration independently validates it against the selected network and expected payment intent.
- QR payload integrity and expiry validation belong in Rust. This foundation does not create signed QR payloads.
- Receipts may only be produced from future verified server state; the foundation does not issue payment receipts.
- Authentication, authorization, database access, lifecycle rules, and background jobs are server-side Rust responsibilities.
- Use Testnet configuration only for development. Do not mix Testnet and public-network URLs, passphrases, or transaction data.
