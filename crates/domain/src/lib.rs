use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    ParentGuardian,
    Student,
    Sponsor,
    InstitutionStaff,
    InstitutionFinanceAdmin,
    PlatformAdmin,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentIntentStatus {
    Draft,
    AwaitingSignature,
    Submitted,
    Confirmed,
    Reconciled,
    Expired,
    Failed,
    Cancelled,
}
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PaymentIntentError {
    #[error("invalid amount")]
    InvalidAmount,
    #[error("invalid asset")]
    InvalidAsset,
    #[error("invalid destination")]
    InvalidDestination,
    #[error("expired")]
    Expired,
    #[error("invalid transition")]
    InvalidTransition,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentIntent {
    pub id: Uuid,
    pub public_reference: String,
    pub institution_id: Uuid,
    pub student_id: Uuid,
    pub invoice_id: Uuid,
    pub amount_minor: i64,
    pub asset_code: String,
    pub destination_account: String,
    pub status: PaymentIntentStatus,
    pub transaction_reference: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub reconciled_at: Option<DateTime<Utc>>,
}
impl PaymentIntent {
    pub fn validate(&self) -> Result<(), PaymentIntentError> {
        if self.amount_minor <= 0 {
            return Err(PaymentIntentError::InvalidAmount);
        }
        if self.asset_code.is_empty() || self.asset_code.len() > 12 {
            return Err(PaymentIntentError::InvalidAsset);
        }
        if self.destination_account.len() != 56 || !self.destination_account.starts_with('G') {
            return Err(PaymentIntentError::InvalidDestination);
        }
        Ok(())
    }
    pub fn transition(
        &mut self,
        next: PaymentIntentStatus,
        now: DateTime<Utc>,
    ) -> Result<(), PaymentIntentError> {
        if now >= self.expires_at
            && !matches!(
                self.status,
                PaymentIntentStatus::Confirmed
                    | PaymentIntentStatus::Reconciled
                    | PaymentIntentStatus::Cancelled
                    | PaymentIntentStatus::Expired
            )
        {
            self.status = PaymentIntentStatus::Expired;
            return Err(PaymentIntentError::Expired);
        }
        let ok = matches!(
            (self.status, next),
            (
                PaymentIntentStatus::Draft,
                PaymentIntentStatus::AwaitingSignature
            ) | (
                PaymentIntentStatus::AwaitingSignature,
                PaymentIntentStatus::Submitted
            ) | (
                PaymentIntentStatus::Submitted,
                PaymentIntentStatus::Confirmed
            ) | (
                PaymentIntentStatus::Confirmed,
                PaymentIntentStatus::Reconciled
            ) | (_, PaymentIntentStatus::Failed)
                | (_, PaymentIntentStatus::Cancelled)
        );
        if !ok {
            return Err(PaymentIntentError::InvalidTransition);
        }
        self.status = next;
        if matches!(next, PaymentIntentStatus::Submitted) {
            self.submitted_at = Some(now)
        }
        if matches!(next, PaymentIntentStatus::Confirmed) {
            self.confirmed_at = Some(now)
        }
        if matches!(next, PaymentIntentStatus::Reconciled) {
            self.reconciled_at = Some(now)
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_transition() {
        let n = Utc::now();
        let mut p = PaymentIntent {
            id: Uuid::new_v4(),
            public_reference: "x".into(),
            institution_id: Uuid::new_v4(),
            student_id: Uuid::new_v4(),
            invoice_id: Uuid::new_v4(),
            amount_minor: 1,
            asset_code: "USDC".into(),
            destination_account: format!("G{}", "A".repeat(55)),
            status: PaymentIntentStatus::Draft,
            transaction_reference: None,
            expires_at: n + chrono::Duration::hours(1),
            created_at: n,
            submitted_at: None,
            confirmed_at: None,
            reconciled_at: None,
        };
        assert_eq!(
            p.transition(PaymentIntentStatus::Confirmed, n),
            Err(PaymentIntentError::InvalidTransition)
        );
    }
}

pub type PaymentIntentId = Uuid;
