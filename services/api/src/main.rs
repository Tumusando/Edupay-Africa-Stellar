use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use chrono::{Duration, Utc};
use edupay_api_contracts::{
    ApiResponse, AssignRoleRequest, CreateInstitutionRequest, CreateInvoiceRequest,
    CreatePaymentIntentRequest, CreateStudentRequest, HealthResponse, InstitutionResponse,
    InvoiceResponse, LoginRequest, PaymentIntentResponse, PaymentQrResponse, RegisterRequest,
    RoleAssignmentResponse, SessionResponse, StudentResponse, UserResponse,
};
use edupay_api_contracts::{
    CheckoutPaymentQrRequest, PaymentCheckoutResponse, ResolvePaymentQrRequest,
};
use edupay_auth::{hash_password, session_token, token_hash, verify_password};
use edupay_database::{MIGRATIONS, create_session, revoke_session, session_user_id, user_by_email};
use edupay_qr::{PaymentQrPayload, decode as decode_qr, encode as encode_qr};
use sqlx::{FromRow, PgPool};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use uuid::Uuid;
#[derive(Clone)]
struct AppState {
    pool: PgPool,
    qr_signing_key: String,
}
#[derive(Debug)]
struct ApiError(StatusCode, &'static str);
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({"error":self.1}))).into_response()
    }
}
type ApiResult<T> = Result<Json<ApiResponse<T>>, ApiError>;
#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let qr_signing_key = std::env::var("QR_SIGNING_KEY").expect("QR_SIGNING_KEY must be set");
    assert!(
        qr_signing_key.len() >= 32,
        "QR_SIGNING_KEY must be at least 32 characters"
    );
    let pool = PgPool::connect(&database_url)
        .await
        .expect("connect to PostgreSQL");
    MIGRATIONS
        .run(&pool)
        .await
        .expect("run database migrations");
    let address = std::env::var("API_BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8080".into())
        .parse::<SocketAddr>()
        .expect("API_BIND_ADDR must be a socket address");
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/v1/auth/register", post(register))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/me", get(me))
        .route("/api/v1/roles", post(assign_role))
        .route(
            "/api/v1/institutions",
            post(create_institution).get(list_institutions),
        )
        .route(
            "/api/v1/institutions/{id}/students",
            post(create_student).get(list_students),
        )
        .route(
            "/api/v1/institutions/{id}/invoices",
            post(create_invoice).get(list_invoices),
        )
        .route(
            "/api/v1/payment-intents",
            post(create_payment_intent).get(list_payment_intents),
        )
        .route("/api/v1/payment-intents/{id}", get(payment_intent))
        .route("/api/v1/payment-intents/{id}/qr", get(payment_qr))
        .route("/api/v1/payment-requests/resolve", post(resolve_payment_qr))
        .route(
            "/api/v1/payment-requests/checkout",
            post(checkout_payment_qr),
        )
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(AppState {
            pool,
            qr_signing_key,
        });
    let listener = tokio::net::TcpListener::bind(address).await.expect("bind");
    tracing::info!(%address,"API listening");
    axum::serve(listener, app).await.expect("serve")
}
async fn health() -> Json<HealthResponse> {
    Json(HealthResponse::healthy())
}
fn valid_email(email: &str) -> bool {
    email.len() <= 254 && email.contains('@') && email.split('@').all(|part| !part.is_empty())
}
async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterRequest>,
) -> ApiResult<UserResponse> {
    if !valid_email(&input.email) || input.password.len() < 12 {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "email or password is invalid",
        ));
    }
    let hash = hash_password(&input.password).map_err(|_| {
        ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not create account",
        )
    })?;
    let id = Uuid::new_v4();
    let email = input.email.trim().to_lowercase();
    let inserted = sqlx::query(
        "INSERT INTO users(id,email,password_hash) VALUES($1,$2,$3) ON CONFLICT(email) DO NOTHING",
    )
    .bind(id)
    .bind(&email)
    .bind(hash)
    .execute(&state.pool)
    .await
    .map_err(|_| {
        ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not create account",
        )
    })?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError(StatusCode::CONFLICT, "account already exists"));
    };
    Ok(Json(ApiResponse {
        data: UserResponse { id, email },
    }))
}
async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> ApiResult<SessionResponse> {
    let email = input.email.trim().to_lowercase();
    let user = user_by_email(&state.pool, &email)
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "could not sign in"))?
        .ok_or(ApiError(StatusCode::UNAUTHORIZED, "invalid credentials"))?;
    verify_password(&input.password, &user.password_hash)
        .map_err(|_| ApiError(StatusCode::UNAUTHORIZED, "invalid credentials"))?;
    let token = session_token();
    let expires_at = Utc::now() + Duration::hours(12);
    create_session(&state.pool, user.id, &token_hash(&token), expires_at)
        .await
        .map_err(|_| {
            ApiError(
                StatusCode::INTERNAL_SERVER_ERROR,
                "could not create session",
            )
        })?;
    Ok(Json(ApiResponse {
        data: SessionResponse { token, expires_at },
    }))
}
async fn principal(pool: &PgPool, headers: &HeaderMap) -> Result<Uuid, ApiError> {
    let raw = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError(StatusCode::UNAUTHORIZED, "missing bearer token"))?;
    session_user_id(pool, &token_hash(raw))
        .await
        .map_err(|_| {
            ApiError(
                StatusCode::INTERNAL_SERVER_ERROR,
                "could not validate session",
            )
        })?
        .ok_or(ApiError(
            StatusCode::UNAUTHORIZED,
            "invalid or expired session",
        ))
}
async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<StatusCode, ApiError> {
    let raw = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError(StatusCode::UNAUTHORIZED, "missing bearer token"))?;
    revoke_session(&state.pool, &token_hash(raw))
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "could not end session"))?;
    Ok(StatusCode::NO_CONTENT)
}
async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<UserResponse> {
    let id = principal(&state.pool, &headers).await?;
    let user = sqlx::query_as::<_, UserRow>("SELECT id,email FROM users WHERE id=$1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "could not load account"))?
        .ok_or(ApiError(StatusCode::UNAUTHORIZED, "invalid session"))?;
    Ok(Json(ApiResponse {
        data: UserResponse {
            id: user.id,
            email: user.email,
        },
    }))
}
#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
}
async fn is_platform_admin(pool: &PgPool, user_id: Uuid) -> Result<bool, ApiError> {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM roles WHERE user_id=$1 AND role='platform_admin')",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|_| {
        ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not authorize request",
        )
    })
}
fn valid_stellar_account(value: &str) -> bool {
    value.len() == 56 && value.starts_with('G')
}
async fn create_institution(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateInstitutionRequest>,
) -> ApiResult<InstitutionResponse> {
    let user_id = principal(&state.pool, &headers).await?;
    if !is_platform_admin(&state.pool, user_id).await? {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "platform administrator role required",
        ));
    }
    let name = input.name.trim();
    if name.is_empty() || name.len() > 160 || !valid_stellar_account(&input.stellar_destination) {
        return Err(ApiError(StatusCode::BAD_REQUEST, "invalid institution"));
    }
    let row=sqlx::query_as::<_,InstitutionRow>("INSERT INTO institutions(name,stellar_destination) VALUES($1,$2) RETURNING id,name,stellar_destination,created_at").bind(name).bind(input.stellar_destination).fetch_one(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not create institution"))?;
    Ok(Json(ApiResponse { data: row.into() }))
}
async fn list_institutions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Vec<InstitutionResponse>> {
    let user_id = principal(&state.pool, &headers).await?;
    let rows=sqlx::query_as::<_,InstitutionRow>("SELECT DISTINCT i.id,i.name,i.stellar_destination,i.created_at FROM institutions i JOIN roles r ON r.institution_id=i.id WHERE r.user_id=$1 UNION SELECT i.id,i.name,i.stellar_destination,i.created_at FROM institutions i WHERE EXISTS(SELECT 1 FROM roles WHERE user_id=$1 AND role='platform_admin') ORDER BY name").bind(user_id).fetch_all(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not load institutions"))?;
    Ok(Json(ApiResponse {
        data: rows.into_iter().map(Into::into).collect(),
    }))
}
async fn create_student(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(institution_id): Path<Uuid>,
    Json(input): Json<CreateStudentRequest>,
) -> ApiResult<StudentResponse> {
    let user_id = principal(&state.pool, &headers).await?;
    if !may_manage(&state.pool, user_id, institution_id).await? {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "not allowed for this institution",
        ));
    };
    let name = input.name.trim();
    if name.is_empty() || name.len() > 160 {
        return Err(ApiError(StatusCode::BAD_REQUEST, "invalid student name"));
    };
    let row=sqlx::query_as::<_,StudentRow>("INSERT INTO students(user_id,institution_id,name) VALUES($1,$2,$3) RETURNING id,institution_id,name,user_id,created_at").bind(input.user_id).bind(institution_id).bind(name).fetch_one(&state.pool).await.map_err(|_|ApiError(StatusCode::BAD_REQUEST,"could not create student"))?;
    Ok(Json(ApiResponse { data: row.into() }))
}
async fn list_students(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(institution_id): Path<Uuid>,
) -> ApiResult<Vec<StudentResponse>> {
    let user_id = principal(&state.pool, &headers).await?;
    if !may_manage(&state.pool, user_id, institution_id).await? {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "not allowed for this institution",
        ));
    };
    let rows=sqlx::query_as::<_,StudentRow>("SELECT id,institution_id,name,user_id,created_at FROM students WHERE institution_id=$1 ORDER BY created_at DESC").bind(institution_id).fetch_all(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not load students"))?;
    Ok(Json(ApiResponse {
        data: rows.into_iter().map(Into::into).collect(),
    }))
}
async fn create_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(institution_id): Path<Uuid>,
    Json(input): Json<CreateInvoiceRequest>,
) -> ApiResult<InvoiceResponse> {
    let user_id = principal(&state.pool, &headers).await?;
    if !may_manage(&state.pool, user_id, institution_id).await? {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "not allowed for this institution",
        ));
    };
    if input.amount_minor <= 0 || input.due_at <= Utc::now() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "invalid invoice"));
    };
    let row=sqlx::query_as::<_,InvoiceRow>("WITH invoice AS (INSERT INTO invoices(institution_id,student_id,amount_minor,due_at) SELECT $1,$2,$3,$4 WHERE EXISTS(SELECT 1 FROM students WHERE id=$2 AND institution_id=$1) RETURNING id,institution_id,student_id,amount_minor,due_at,created_at), balance AS (INSERT INTO invoice_balances(invoice_id) SELECT id FROM invoice RETURNING invoice_id,amount_paid_minor) SELECT invoice.id,invoice.institution_id,invoice.student_id,invoice.amount_minor,balance.amount_paid_minor,invoice.due_at,invoice.created_at FROM invoice JOIN balance ON balance.invoice_id=invoice.id").bind(institution_id).bind(input.student_id).bind(input.amount_minor).bind(input.due_at).fetch_optional(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not create invoice"))?.ok_or(ApiError(StatusCode::BAD_REQUEST,"student does not belong to institution"))?;
    Ok(Json(ApiResponse { data: row.into() }))
}
async fn list_invoices(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(institution_id): Path<Uuid>,
) -> ApiResult<Vec<InvoiceResponse>> {
    let user_id = principal(&state.pool, &headers).await?;
    if !may_manage(&state.pool, user_id, institution_id).await? {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "not allowed for this institution",
        ));
    };
    let rows=sqlx::query_as::<_,InvoiceRow>("SELECT i.id,i.institution_id,i.student_id,i.amount_minor,b.amount_paid_minor,i.due_at,i.created_at FROM invoices i JOIN invoice_balances b ON b.invoice_id=i.id WHERE i.institution_id=$1 ORDER BY i.created_at DESC").bind(institution_id).fetch_all(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not load invoices"))?;
    Ok(Json(ApiResponse {
        data: rows.into_iter().map(Into::into).collect(),
    }))
}
#[derive(FromRow)]
struct InstitutionRow {
    id: Uuid,
    name: String,
    stellar_destination: String,
    created_at: chrono::DateTime<Utc>,
}
impl From<InstitutionRow> for InstitutionResponse {
    fn from(r: InstitutionRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            stellar_destination: r.stellar_destination,
            created_at: r.created_at,
        }
    }
}
#[derive(FromRow)]
struct StudentRow {
    id: Uuid,
    institution_id: Uuid,
    name: String,
    user_id: Option<Uuid>,
    created_at: chrono::DateTime<Utc>,
}
impl From<StudentRow> for StudentResponse {
    fn from(r: StudentRow) -> Self {
        Self {
            id: r.id,
            institution_id: r.institution_id,
            name: r.name,
            user_id: r.user_id,
            created_at: r.created_at,
        }
    }
}
#[derive(FromRow)]
struct InvoiceRow {
    id: Uuid,
    institution_id: Uuid,
    student_id: Uuid,
    amount_minor: i64,
    amount_paid_minor: i64,
    due_at: chrono::DateTime<Utc>,
    created_at: chrono::DateTime<Utc>,
}
impl From<InvoiceRow> for InvoiceResponse {
    fn from(r: InvoiceRow) -> Self {
        Self {
            id: r.id,
            institution_id: r.institution_id,
            student_id: r.student_id,
            amount_minor: r.amount_minor,
            amount_paid_minor: r.amount_paid_minor,
            due_at: r.due_at,
            created_at: r.created_at,
        }
    }
}
async fn assign_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<AssignRoleRequest>,
) -> ApiResult<RoleAssignmentResponse> {
    let actor = principal(&state.pool, &headers).await?;
    if !is_platform_admin(&state.pool, actor).await? {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "platform administrator role required",
        ));
    }
    let allowed = [
        "parent_guardian",
        "student",
        "sponsor",
        "institution_staff",
        "institution_finance_admin",
        "platform_admin",
    ];
    if !allowed.contains(&input.role.as_str())
        || (input.role == "platform_admin") != input.institution_id.is_none()
    {
        return Err(ApiError(StatusCode::BAD_REQUEST, "invalid role scope"));
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id=$1)")
        .bind(input.user_id)
        .fetch_one(&state.pool)
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "could not assign role"))?;
    if !exists {
        return Err(ApiError(StatusCode::NOT_FOUND, "user not found"));
    }
    sqlx::query(
        "INSERT INTO roles(user_id,role,institution_id) VALUES($1,$2,$3) ON CONFLICT DO NOTHING",
    )
    .bind(input.user_id)
    .bind(&input.role)
    .bind(input.institution_id)
    .execute(&state.pool)
    .await
    .map_err(|_| ApiError(StatusCode::BAD_REQUEST, "could not assign role"))?;
    Ok(Json(ApiResponse {
        data: RoleAssignmentResponse {
            user_id: input.user_id,
            role: input.role,
            institution_id: input.institution_id,
        },
    }))
}
async fn resolve_payment_qr(
    State(state): State<AppState>,
    Json(input): Json<ResolvePaymentQrRequest>,
) -> ApiResult<PaymentIntentResponse> {
    let payload = decode_qr(&input.payload, state.qr_signing_key.as_bytes(), Utc::now())
        .map_err(|_| ApiError(StatusCode::BAD_REQUEST, "invalid or expired payment QR"))?;
    let row=sqlx::query_as::<_,PaymentIntentRow>("SELECT id,public_reference,institution_id,student_id,invoice_id,amount_minor,asset_code,destination_account,status,expires_at,created_at FROM payment_intents WHERE id=$1 AND status='awaiting_signature'").bind(payload.payment_intent_id).fetch_optional(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not resolve payment request"))?.ok_or(ApiError(StatusCode::NOT_FOUND,"payment request not found"))?;
    if row.public_reference != payload.public_reference
        || row.amount_minor != payload.amount_minor
        || row.asset_code != payload.asset_code
        || row.destination_account != payload.destination_account
        || row.expires_at <= Utc::now()
    {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "payment request is no longer valid",
        ));
    }
    Ok(Json(ApiResponse { data: row.into() }))
}
async fn checkout_payment_qr(
    State(state): State<AppState>,
    Json(input): Json<CheckoutPaymentQrRequest>,
) -> ApiResult<PaymentCheckoutResponse> {
    if input.amount_minor <= 0 || input.idempotency_key.len() < 16 {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "invalid payment amount or idempotency key",
        ));
    }
    let payload = decode_qr(&input.payload, state.qr_signing_key.as_bytes(), Utc::now())
        .map_err(|_| ApiError(StatusCode::BAD_REQUEST, "invalid or expired payment QR"))?;
    let source=sqlx::query_as::<_,CheckoutSourceRow>("SELECT p.id,p.public_reference,p.institution_id,p.student_id,p.invoice_id,p.amount_minor,p.asset_code,p.destination_account,p.status,p.expires_at,p.created_at,i.name AS institution_name,s.name AS student_name,(inv.amount_minor-b.amount_paid_minor) AS outstanding_minor FROM payment_intents p JOIN institutions i ON i.id=p.institution_id JOIN students s ON s.id=p.student_id JOIN invoices inv ON inv.id=p.invoice_id JOIN invoice_balances b ON b.invoice_id=inv.id WHERE p.id=$1 AND p.status='awaiting_signature'").bind(payload.payment_intent_id).fetch_optional(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not start checkout"))?.ok_or(ApiError(StatusCode::NOT_FOUND,"payment request not found"))?;
    if source.public_reference != payload.public_reference
        || source.amount_minor != payload.amount_minor
        || source.asset_code != payload.asset_code
        || source.destination_account != payload.destination_account
        || source.expires_at <= Utc::now()
    {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "payment request is no longer valid",
        ));
    }
    if input.amount_minor > source.outstanding_minor {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "amount exceeds outstanding school-fee balance",
        ));
    }
    let created=sqlx::query_as::<_,PaymentIntentRow>("INSERT INTO payment_intents(public_reference,institution_id,student_id,invoice_id,amount_minor,asset_code,destination_account,status,expires_at,idempotency_key) VALUES($1,$2,$3,$4,$5,$6,$7,'awaiting_signature',$8,$9) RETURNING id,public_reference,institution_id,student_id,invoice_id,amount_minor,asset_code,destination_account,status,expires_at,created_at").bind(format!("EP-{}",Uuid::new_v4().simple())).bind(source.institution_id).bind(source.student_id).bind(source.invoice_id).bind(input.amount_minor).bind(source.asset_code).bind(source.destination_account).bind(source.expires_at).bind(input.idempotency_key).fetch_one(&state.pool).await.map_err(|_|ApiError(StatusCode::CONFLICT,"could not create checkout payment request"))?;
    Ok(Json(ApiResponse {
        data: PaymentCheckoutResponse {
            payment_intent: created.into(),
            institution_name: source.institution_name,
            student_name: source.student_name,
            outstanding_minor: source.outstanding_minor,
        },
    }))
}
async fn payment_qr(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<PaymentQrResponse> {
    let user_id = principal(&state.pool, &headers).await?;
    let row=sqlx::query_as::<_,PaymentIntentRow>("SELECT p.id,p.public_reference,p.institution_id,p.student_id,p.invoice_id,p.amount_minor,p.asset_code,p.destination_account,p.status,p.expires_at,p.created_at FROM payment_intents p WHERE p.id=$1").bind(id).fetch_optional(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not load payment intent"))?.ok_or(ApiError(StatusCode::NOT_FOUND,"payment intent not found"))?;
    if !may_manage(&state.pool, user_id, row.institution_id).await? {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "not allowed for this institution",
        ));
    }
    let expires_at = std::cmp::min(row.expires_at, Utc::now() + Duration::minutes(15));
    let payload = encode_qr(
        &PaymentQrPayload {
            payment_intent_id: row.id,
            public_reference: row.public_reference,
            amount_minor: row.amount_minor,
            asset_code: row.asset_code,
            destination_account: row.destination_account,
            expires_at,
        },
        state.qr_signing_key.as_bytes(),
    )
    .map_err(|_| {
        ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not create QR payload",
        )
    })?;
    Ok(Json(ApiResponse {
        data: PaymentQrResponse {
            payload,
            expires_at,
        },
    }))
}
async fn may_manage(pool: &PgPool, user_id: Uuid, institution_id: Uuid) -> Result<bool, ApiError> {
    sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM roles WHERE user_id=$1 AND (role='platform_admin' OR (institution_id=$2 AND role IN ('institution_staff','institution_finance_admin'))))").bind(user_id).bind(institution_id).fetch_one(pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not authorize request"))
}
fn valid_payment(i: &CreatePaymentIntentRequest) -> bool {
    i.amount_minor > 0
        && !i.asset_code.is_empty()
        && i.asset_code.len() <= 12
        && i.asset_code.chars().all(|c| c.is_ascii_alphanumeric())
        && i.destination_account.len() == 56
        && i.destination_account.starts_with('G')
        && i.idempotency_key.len() >= 16
        && i.expires_at > Utc::now()
}
async fn create_payment_intent(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(i): Json<CreatePaymentIntentRequest>,
) -> ApiResult<PaymentIntentResponse> {
    let user_id = principal(&state.pool, &headers).await?;
    if !valid_payment(&i) {
        return Err(ApiError(StatusCode::BAD_REQUEST, "invalid payment intent"));
    }
    if !may_manage(&state.pool, user_id, i.institution_id).await? {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "not allowed for this institution",
        ));
    };
    let row=sqlx::query_as::<_,PaymentIntentRow>("INSERT INTO payment_intents(public_reference,institution_id,student_id,invoice_id,amount_minor,asset_code,destination_account,status,expires_at,idempotency_key) SELECT $1,$2,$3,$4,$5,$6,$7,'awaiting_signature',$8,$9 WHERE EXISTS(SELECT 1 FROM invoices WHERE id=$4 AND institution_id=$2 AND student_id=$3) RETURNING id,public_reference,institution_id,student_id,invoice_id,amount_minor,asset_code,destination_account,status,expires_at,created_at").bind(format!("EP-{}",Uuid::new_v4().simple())).bind(i.institution_id).bind(i.student_id).bind(i.invoice_id).bind(i.amount_minor).bind(i.asset_code.to_uppercase()).bind(i.destination_account).bind(i.expires_at).bind(i.idempotency_key).fetch_optional(&state.pool).await.map_err(|_|ApiError(StatusCode::CONFLICT,"payment intent could not be created"))?.ok_or(ApiError(StatusCode::BAD_REQUEST,"invoice does not match payment details"))?;
    Ok(Json(ApiResponse { data: row.into() }))
}
async fn list_payment_intents(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Vec<PaymentIntentResponse>> {
    let user_id = principal(&state.pool, &headers).await?;
    let rows=sqlx::query_as::<_,PaymentIntentRow>("SELECT p.id,p.public_reference,p.institution_id,p.student_id,p.invoice_id,p.amount_minor,p.asset_code,p.destination_account,p.status,p.expires_at,p.created_at FROM payment_intents p WHERE EXISTS(SELECT 1 FROM roles r WHERE r.user_id=$1 AND (r.role='platform_admin' OR (r.institution_id=p.institution_id AND r.role IN ('institution_staff','institution_finance_admin')))) ORDER BY p.created_at DESC").bind(user_id).fetch_all(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not load payment intents"))?;
    Ok(Json(ApiResponse {
        data: rows.into_iter().map(Into::into).collect(),
    }))
}
async fn payment_intent(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<PaymentIntentResponse> {
    let user_id = principal(&state.pool, &headers).await?;
    let row=sqlx::query_as::<_,PaymentIntentRow>("SELECT p.id,p.public_reference,p.institution_id,p.student_id,p.invoice_id,p.amount_minor,p.asset_code,p.destination_account,p.status,p.expires_at,p.created_at FROM payment_intents p WHERE p.id=$1 AND EXISTS(SELECT 1 FROM roles r WHERE r.user_id=$2 AND (r.role='platform_admin' OR (r.institution_id=p.institution_id AND r.role IN ('institution_staff','institution_finance_admin'))))").bind(id).bind(user_id).fetch_optional(&state.pool).await.map_err(|_|ApiError(StatusCode::INTERNAL_SERVER_ERROR,"could not load payment intent"))?.ok_or(ApiError(StatusCode::NOT_FOUND,"payment intent not found"))?;
    Ok(Json(ApiResponse { data: row.into() }))
}
#[derive(FromRow)]
struct CheckoutSourceRow {
    id: Uuid,
    public_reference: String,
    institution_id: Uuid,
    student_id: Uuid,
    invoice_id: Uuid,
    amount_minor: i64,
    asset_code: String,
    destination_account: String,
    status: String,
    expires_at: chrono::DateTime<Utc>,
    created_at: chrono::DateTime<Utc>,
    institution_name: String,
    student_name: String,
    outstanding_minor: i64,
}
#[derive(FromRow)]
struct PaymentIntentRow {
    id: Uuid,
    public_reference: String,
    institution_id: Uuid,
    student_id: Uuid,
    invoice_id: Uuid,
    amount_minor: i64,
    asset_code: String,
    destination_account: String,
    status: String,
    expires_at: chrono::DateTime<Utc>,
    created_at: chrono::DateTime<Utc>,
}
impl From<PaymentIntentRow> for PaymentIntentResponse {
    fn from(r: PaymentIntentRow) -> Self {
        Self {
            id: r.id,
            public_reference: r.public_reference,
            institution_id: r.institution_id,
            student_id: r.student_id,
            invoice_id: r.invoice_id,
            amount_minor: r.amount_minor,
            asset_code: r.asset_code,
            destination_account: r.destination_account,
            status: r.status,
            expires_at: r.expires_at,
            created_at: r.created_at,
        }
    }
}
