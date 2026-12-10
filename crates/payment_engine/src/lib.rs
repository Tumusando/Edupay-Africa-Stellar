//! Rust-owned payment lifecycle boundary. No transfer execution exists in Phase 1.
use edupay_domain::PaymentIntentId;
#[derive(Debug, thiserror::Error)]
pub enum PaymentEngineError {
    #[error("payment execution is not enabled in the foundation")]
    NotEnabled,
}
pub trait PaymentEngine: Send + Sync {
    fn begin(&self, intent_id: PaymentIntentId) -> Result<(), PaymentEngineError>;
}
