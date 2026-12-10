//! Signed, short-lived QR payloads. The QR code does not contain a private key.
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use thiserror::Error;
use uuid::Uuid;
type HmacSha256 = Hmac<Sha256>;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentQrPayload {
    pub payment_intent_id: Uuid,
    pub public_reference: String,
    pub amount_minor: i64,
    pub asset_code: String,
    pub asset_issuer: Option<String>,
    pub destination_account: String,
    pub expires_at: DateTime<Utc>,
}
#[derive(Debug, Error)]
pub enum QrError {
    #[error("invalid QR payload")]
    Invalid,
    #[error("QR signature is invalid")]
    InvalidSignature,
    #[error("QR code has expired")]
    Expired,
}
pub fn encode(payload: &PaymentQrPayload, secret: &[u8]) -> Result<String, QrError> {
    let body = URL_SAFE_NO_PAD.encode(serde_json::to_vec(payload).map_err(|_| QrError::Invalid)?);
    let mut mac = HmacSha256::new_from_slice(secret).map_err(|_| QrError::Invalid)?;
    mac.update(body.as_bytes());
    Ok(format!(
        "edupay://pay/{body}.{}",
        URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
    ))
}
pub fn decode(value: &str, secret: &[u8], now: DateTime<Utc>) -> Result<PaymentQrPayload, QrError> {
    let encoded = value
        .strip_prefix("edupay://pay/")
        .ok_or(QrError::Invalid)?;
    let (body, signature) = encoded.rsplit_once('.').ok_or(QrError::Invalid)?;
    let mut mac = HmacSha256::new_from_slice(secret).map_err(|_| QrError::Invalid)?;
    mac.update(body.as_bytes());
    mac.verify_slice(
        &URL_SAFE_NO_PAD
            .decode(signature)
            .map_err(|_| QrError::Invalid)?,
    )
    .map_err(|_| QrError::InvalidSignature)?;
    let payload = serde_json::from_slice::<PaymentQrPayload>(
        &URL_SAFE_NO_PAD.decode(body).map_err(|_| QrError::Invalid)?,
    )
    .map_err(|_| QrError::Invalid)?;
    if payload.expires_at <= now {
        return Err(QrError::Expired);
    }
    Ok(payload)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_payload_round_trips() {
        let now = Utc::now();
        let p = PaymentQrPayload {
            payment_intent_id: Uuid::new_v4(),
            public_reference: "EP-test".into(),
            amount_minor: 100,
            asset_code: "USDC".into(),
            destination_account: format!("G{}", "A".repeat(55)),
            expires_at: now + chrono::Duration::minutes(5),
        };
        let code = encode(&p, b"test-secret").unwrap();
        assert_eq!(
            decode(&code, b"test-secret", now)
                .unwrap()
                .payment_intent_id,
            p.payment_intent_id
        );
        assert!(decode(&code, b"other-secret", now).is_err());
    }
}
