use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
}
impl HealthResponse {
    pub const fn healthy() -> Self {
        Self {
            status: "ok",
            service: "edupay-africa-stellar-api",
        }
    }
}
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}
#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub token: String,
    pub expires_at: DateTime<Utc>,
}
#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
}
#[derive(Debug, Deserialize)]
pub struct CreateInstitutionRequest {
    pub name: String,
    pub stellar_destination: String,
}
#[derive(Debug, Serialize)]
pub struct InstitutionResponse {
    pub id: Uuid,
    pub name: String,
    pub stellar_destination: String,
    pub created_at: DateTime<Utc>,
}
#[derive(Debug, Deserialize)]
pub struct CreateStudentRequest {
    pub name: String,
    pub user_id: Option<Uuid>,
}
#[derive(Debug, Serialize)]
pub struct StudentResponse {
    pub id: Uuid,
    pub institution_id: Uuid,
    pub name: String,
    pub user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}
#[derive(Debug, Deserialize)]
pub struct CreateInvoiceRequest {
    pub student_id: Uuid,
    pub amount_minor: i64,
    pub due_at: DateTime<Utc>,
}
#[derive(Debug, Serialize)]
pub struct InvoiceResponse {
    pub id: Uuid,
    pub institution_id: Uuid,
    pub student_id: Uuid,
    pub amount_minor: i64,
    pub amount_paid_minor: i64,
    pub due_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}
#[derive(Debug, Deserialize)]
pub struct CreatePaymentIntentRequest {
    pub institution_id: Uuid,
    pub student_id: Uuid,
    pub invoice_id: Uuid,
    pub amount_minor: i64,
    pub asset_code: String,
    pub destination_account: String,
    pub expires_at: DateTime<Utc>,
    pub idempotency_key: String,
}
#[derive(Debug, Serialize)]
pub struct PaymentIntentResponse {
    pub id: Uuid,
    pub public_reference: String,
    pub institution_id: Uuid,
    pub student_id: Uuid,
    pub invoice_id: Uuid,
    pub amount_minor: i64,
    pub asset_code: String,
    pub destination_account: String,
    pub status: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}
#[derive(Debug, Serialize)]
pub struct PaymentQrResponse {
    pub payload: String,
    pub expires_at: DateTime<Utc>,
}
#[derive(Debug, Deserialize)]
pub struct AssignRoleRequest {
    pub user_id: Uuid,
    pub role: String,
    pub institution_id: Option<Uuid>,
}
#[derive(Debug, Serialize)]
pub struct RoleAssignmentResponse {
    pub user_id: Uuid,
    pub role: String,
    pub institution_id: Option<Uuid>,
}
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub data: T,
}
#[derive(Debug, Serialize)]
pub struct RouteInfo {
    pub route: &'static str,
    pub status: &'static str,
}
#[derive(Debug, Deserialize)]
pub struct ResolvePaymentQrRequest {
    pub payload: String,
}
#[derive(Debug, Deserialize)]
pub struct CheckoutPaymentQrRequest {
    pub payload: String,
    pub amount_minor: i64,
    pub idempotency_key: String,
}
#[derive(Debug, Serialize)]
pub struct PaymentCheckoutResponse {
    pub payment_intent: PaymentIntentResponse,
    pub institution_name: String,
    pub student_name: String,
    pub outstanding_minor: i64,
}
