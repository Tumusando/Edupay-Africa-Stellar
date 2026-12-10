# EduPay Africa 🌍🎓

![EduPay Africa Logo](docs/logo.png)

EduPay Africa is a **Stellar-powered education payment platform** enabling
**fast, low-cost, and transparent** school fee and scholarship payments across Africa.
It empowers **schools, students, and parents** to manage payments efficiently.

---

## 🚨 Problem

In many parts of East Africa:


-Many parents do not have access to reliable banking systems

-School payments are often done manually or through expensive transfers

-Cross-border payments are slow and costly

-Schools struggle to track and verify payments

---

## 💡 Solution

EduPay Africa leverages the Stellar blockchain to:

-EduPay Africa solves this problem by using the Stellar blockchain to enable fast, low-cost, and transparent school fee payments.

Parents can send payments digitally, schools can verify them instantly, and every transaction is recorded on the blockchain for transparency.

- Enable instant school fee payments using USDC
- Provide transparent, on-chain payment records
- Allow donors and NGOs to fund students directly
- Support cross-border education payments

---

## ⭐ Why Stellar?

- ⚡ Fast settlement (seconds)
- 💸 Extremely low transaction fees
- 🪙 Native support for stablecoins (USDC)
- 🌍 Designed for cross-border payments
- 🔍 Transparent and secure ledger
  
---

## 🧱 Architecture

![EduPay Architecture](docs/architecture.png)

- Frontend: React (implemented)
- Backend: Rust (Axum) with PostgreSQL via SQLx 
- Blockchain: Stellar Network
- Smart Contracts: Soroban (Rust)
- Payments: USDC on Stellar
- Wallets: browser wallet interaction only; EduPay never stores private keys

---

### 🎓 Education Coverage Scope (End-to-End)

EduPay Africa is designed to support the full education journey:

- Early Childhood Education (Nursery / Kindergarten)
- Primary Education
- Lower Secondary Education
- Upper Secondary Education
- Technical & Vocational Education (TVET)
- Colleges & Professional Institutes
- Undergraduate Degree Programs
- Postgraduate Programs (Masters & PhD)
- Professional Certifications
- Cross-border education programs within Africa
-----

## 🔑 Core Features

### Implemented

- Rust Axum payment-intent API (Phase 2)
- Transaction history (`/pay/history`)
- Input validation (amount, receiver)
- Basic authorization layer (API key)
- Secure transaction logging (JSON)
- Server-controlled payment-intent lifecycle; real Stellar verification is reserved for Phase 3

### Planned

- Frontend dashboard (Web/Mobile)
- Live Stellar blockchain payments
- User accounts & roles
- Scholarships & donor funding flows
- Smart contract integration
- User wallet creation (students, parents, schools)
- School fee payments via Stellar
- Scholarship & bursary distribution
- On-chain transaction transparency

---

## 🚀 Project Status

**Current Stage: MVP Prototype**

EduPay Africa is currently in its Minimum Viable Product (MVP) stage, demonstrating the core tuition payment functionality. The platform uses a Rust-first backend (Axum + SQLx) for request processing, validation, authentication, authorization, payment intents, and audit logging. Stellar Testnet transaction submission is intentionally reserved for Phase 3.
---

## 🌍 Impact

- Increased access to education
- Reduced payment costs
- Improved transparency & trust
- Scalable across Africa

---

## 📈 Go-To-Market Strategy

EduPay Africa will grow through strategic partnerships with schools and education institutions across Africa.

### 1. Pilot Schools
EduPay Africa will start by partnering with a small number of pilot schools to test and validate the platform with real tuition payments. This stage helps refine the product based on real user feedback.

### 2. School Administration Integration
Schools will integrate EduPay Africa into their financial systems to manage:
- Tuition payments
- Payment tracking
- Financial reporting

This makes it easier for schools to manage education finances in one platform.

### 3. Teacher & Staff Salary Payments
Schools will also be able to pay **teachers and staff salaries through EduPay Africa**.  
By processing payroll through the platform, teachers and employees become active users, significantly increasing adoption.

### 4. NGO & Scholarship Partnerships
EduPay Africa will partner with NGOs and scholarship providers to distribute **student funding transparently using blockchain**, ensuring that funds reach the intended students.

### 5. Student & Parent Adoption
Students and parents will access EduPay Africa through a simple digital platform to:
- Pay school fees
- Track payment history
- Receive scholarship funding

### 6. Regional Expansion
After validating the model with partner schools, EduPay Africa will expand to support **cross-border education payments across multiple African countries**.


## 🗺️ Roadmap

### Phase 1: School Fee Payments MVP ✅
- Soroban Smart Contract deployed
- Tuition payment & tracking
- Blockchain-based storage

### Phase 2: Scholarships & Donor Funding
- Transparent scholarship distribution
- Donor tracking dashboard
- On-chain funding verification

### Phase 3: Education Services Expansion
- Transport booking & payments
- Visa processing support
- Student health services integration

### Phase 4: EduPay Marketplace
- Books, uniforms, devices
- Escrow smart contracts
- Verified sellers

### Phase 5: Job & Opportunity Portal
- Teacher recruitment
- Internship listings
- Scholarship opportunities

### Phase 6: Multi-Country Expansion
- Cross-border student payments
- Regional compliance layer

### Phase 7: Smart Contract Compliance & Governance
- Regulatory compliance tools
- On-chain auditability
- DAO-style governance

---

## 🔐 License

This project is protected under a proprietary license.  
Unauthorized copying, modification, distribution, or use of this code is strictly prohibited.

---

## 👩‍💻 Author

**Sandrine TUMUKUNDE**  
Solo Builder | Africa  
Built with ❤️ on Stellar



