# EduPay Africa — QA and Submission Checklist

## Goal

Show one complete, reliable flow:

`User login/signup -> Dashboard -> Make payment -> See status -> View payment history`

Only mark an item complete after testing it in the running application.

## Test checklist

### Account and navigation

- [ ] The application starts using the documented command.
- [ ] Login accepts valid details.
- [ ] Invalid login shows a clear error message.
- [ ] Signup validates required fields.
- [ ] The user can move between Dashboard, Payments, Profile and History.
- [ ] The layout works on both a phone-sized screen and a desktop screen.

### Payment

- [ ] A valid amount is accepted.
- [ ] An empty, zero or negative amount is rejected.
- [ ] An invalid receiver is rejected.
- [ ] A payment request returns a clear status.
- [ ] A failed request does not appear as successful.
- [ ] The user sees a useful message when the API is unavailable.

### History and security

- [ ] A completed payment appears in payment history.
- [ ] The history shows amount, receiver, status and date where available.
- [ ] Protected API requests require the expected authorization.
- [ ] No private key or secret is displayed in the frontend.
- [ ] `.env.example` contains names of required variables without real secrets.

## Bug reporting format

For every bug, record:

- **Title:** short description
- **Steps:** how to reproduce it
- **Expected:** what should happen
- **Actual:** what happened
- **Priority:** blocker, high, medium or low
- **Owner:** person responsible for fixing it

## Demo script

1. Introduce the problem: school-fee payments can be slow, expensive and hard to verify.
2. Open EduPay Africa and show the main dashboard.
3. Log in or create a demo account.
4. Start a school-fee payment with valid sample data.
5. Show the returned payment status.
6. Open payment history and show the recorded transaction.
7. Demonstrate one validation error, such as an invalid amount.
8. Explain how Stellar provides fast, transparent settlement. Do not claim a live on-chain transaction unless it is visible on Stellar Testnet.

## Submission package

- [ ] Working source code
- [ ] README with setup and usage instructions
- [ ] Architecture diagram
- [ ] Test results and known limitations
- [ ] Report
- [ ] Presentation slides
- [ ] Demo screenshots or recording
- [ ] `.env.example` with secrets removed
- [ ] Final check that no passwords, private keys or API secrets are committed

## Final quality rule

Do not add new features during the final review. Fix blockers, make the main demo reliable, and document anything that is not yet implemented.
