//! Receipt domain boundary. Receipts are only issued after a future verified transaction.
use edupay_domain::PaymentIntentId;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptReference {
    pub payment_intent_id: PaymentIntentId,
    pub receipt_number: String,
}
