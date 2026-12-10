//! Background-job boundary. No ledger reconciliation runs in the foundation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    LedgerReconciliation,
    ReceiptDelivery,
}
