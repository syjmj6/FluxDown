//! Cascade 服务端 Sprint 2 —— PostgreSQL + auth/sync + 订阅骨架 + 支付骨架。
//! 契约：FluxDown 仓库 sync/tests.rs mock 形状 + protocol/src/agent.rs wire DTO。

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, patch, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{postgres::PgPoolOptions, types::Json as SqlJson, PgPool};
use std::collections::HashMap;
use uuid::Uuid;

const MIGRATIONS: &str = include_str!("../migrations/0001_init.sql");
type HResult<T> = Result<T, (StatusCode, String)>;

#[derive(Clone)]
struct App {
    pool: PgPool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthRequest {
    email: String,
    password: String,
    #[serde(default)]
    device_id: Option<String>,
    #[serde(default)]
    device_name: Option<String>,
    #[serde(default)]
    device_platform: Option<String>,
    #[serde(default)]
    app_version: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthResponse {
    access_token: String,
    refresh_token: String,
    device_id: String,
    #[serde(default)]
    user: Value,
    #[serde(default)]
    entitlements: Value,
    #[serde(default)]
    current_plan: Option<Value>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PullResponse {
    revision: i64,
    #[serde(default)]
    resync: bool,
    items: Vec<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PushRequest {
    device_id: String,
    items: Vec<PushItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PushItem {
    key: String,
    value: Value,
    version: i64,
    #[serde(default)]
    deleted: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PushResponse {
    revision: i64,
    conflicts: Vec<Value>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MeResponse {
    email: String,
    nickname: String,
    plan: String,
    status: String,
    entitlements: Value,
    current_plan: Option<Value>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceDto {
    id: String,
    device_id: String,
    name: String,
    platform: String,
    created_at: String,
    last_seen: String,
    is_online: bool,
}

fn unauthorized() -> impl IntoResponse {
    (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"code": "unauthorized"})))
}

// ── Auth ──

async fn register(State(app): State<App>, Json(req): Json<AuthRequest>) -> HResult<impl IntoResponse> {
    let email = req.email.to_lowercase();
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM accounts WHERE email = $1)")
        .bind(&email)
        .fetch_one(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    if exists {
        return Ok((StatusCode::CONFLICT, Json(serde_json::json!({"code": "email_taken"}))).into_response());
    }
    let code = Uuid::new_v4().to_string()[..6].to_string();
    println!("[CODE] register {} → code: {}", email, code);
    sqlx::query("INSERT INTO accounts (email, password_hash, verified) VALUES ($1, $2, FALSE)")
        .bind(&email)
        .bind(&req.password)
        .execute(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({"status": "code_sent"}))).into_response())
}

async fn send_code(State(app): State<App>, Json(body): Json<Value>) -> HResult<impl IntoResponse> {
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM accounts WHERE email = $1)")
        .bind(&email)
        .fetch_one(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    if !exists {
        return Ok((StatusCode::NOT_FOUND, Json(serde_json::json!({"code": "not_found"}))).into_response());
    }
    let code = Uuid::new_v4().to_string()[..6].to_string();
    println!("[CODE] send_code {} → code: {}", email, code);
    Ok((StatusCode::OK, Json(serde_json::json!({"status": "code_sent"}))).into_response())
}

async fn verify_code(State(app): State<App>, Json(body): Json<Value>) -> HResult<impl IntoResponse> {
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
    let code = body.get("code").and_then(|v| v.as_str()).unwrap_or("");
    if code.len() != 6 {
        return Ok((StatusCode::UNAUTHORIZED, Json(serde_json::json!({"code": "invalid_code"}))).into_response());
    }
    sqlx::query("UPDATE accounts SET verified = TRUE WHERE email = $1")
        .bind(&email)
        .execute(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    login_inner(&app, email, None)
        .await
        .map(|(status, json)| (status, json).into_response())
}

async fn login(State(app): State<App>, Json(req): Json<AuthRequest>) -> HResult<impl IntoResponse> {
    login_inner(&app, req.email.to_lowercase(), Some(req))
        .await
        .map(|(status, json)| (status, json).into_response())
}

async fn login_inner(
    app: &App,
    email: String,
    req: Option<AuthRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, String)> {
    let row: Option<(bool,)> = sqlx::query_as("SELECT (verified = TRUE) FROM accounts WHERE email = $1")
        .bind(&email)
        .fetch_optional(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    if row != Some((true,)) {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"code": "invalid_credentials"})),
        ));
    }
    let device_id = match req.as_ref().and_then(|r| r.device_id.clone()) {
        Some(d) if !d.is_empty() => d,
        _ => Uuid::new_v4().to_string(),
    };
    let access = Uuid::new_v4().to_string();
    let refresh = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO sessions (access_token, email, device_id) VALUES ($1, $2, $3)")
        .bind(&access)
        .bind(&email)
        .bind(&device_id)
        .execute(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    sqlx::query("INSERT INTO sync_revision (email, revision) VALUES ($1, 0) ON CONFLICT DO NOTHING")
        .bind(&email)
        .execute(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    sqlx::query(
        "INSERT INTO devices (email, device_id, name, platform) VALUES ($1, $2, $3, $4) ON CONFLICT (device_id) DO UPDATE SET last_seen = now()",
    )
    .bind(&email)
    .bind(&device_id)
    .bind(req.as_ref().and_then(|r| r.device_name.clone()).unwrap_or_default())
    .bind(req.as_ref().and_then(|r| r.device_platform.clone()).unwrap_or_default())
    .execute(&app.pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    let (is_pro, ents) = membership_entitlements(&app, &email).await?;
    let plan_code = if is_pro { "pro" } else { "free" };
    let resp = AuthResponse {
        access_token: access,
        refresh_token: refresh,
        device_id,
        user: serde_json::json!({"email": email, "nickname": "", "plan": plan_code, "status": "active"}),
        entitlements: ents,
        current_plan: Some(serde_json::json!({
            "planCode": plan_code,
            "planName": if is_pro { "Pro" } else { "Free" },
        })),
    };
    let body = serde_json::to_value(&resp).unwrap_or(serde_json::Value::Null);
    Ok((StatusCode::OK, Json(body)))
}

/// 读 Waffo 会员状态 → (是否 pro, 权益 map)。active = pro 档（云同步权益），其余 = free。
async fn membership_entitlements(app: &App, email: &str) -> HResult<(bool, Value)> {
    let membership: Option<(String,)> = sqlx::query_as(
        "SELECT status FROM waffo_memberships WHERE buyer_email = $1",
    )
    .bind(email)
    .fetch_optional(&app.pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    let is_pro = matches!(membership.as_ref().map(|m| m.0.as_str()), Some("active"));
    let ents = if is_pro {
        serde_json::json!({
            "cloudSync": true,
            "remoteDevices": 5,
            "downloadUnlimited": true,
            "videoGrab": true,
        })
    } else {
        serde_json::json!({})
    };
    Ok((is_pro, ents))
}

async fn logout(State(app): State<App>, headers: HeaderMap) -> impl IntoResponse {
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        if let Some(token) = auth.strip_prefix("Bearer ") {
            sqlx::query("DELETE FROM sessions WHERE access_token = $1")
                .bind(token)
                .execute(&app.pool)
                .await
                .ok();
        }
    }
    StatusCode::NO_CONTENT.into_response()
}

// ── 鉴权辅助 ──

async fn auth_email(app: &App, headers: &HeaderMap) -> Option<String> {
    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))?;
    let row = sqlx::query_as::<_, (String,)>("SELECT email FROM sessions WHERE access_token = $1")
        .bind(auth)
        .fetch_optional(&app.pool)
        .await
        .ok()?;
    row.map(|r| r.0)
}

// ── Sync ──

async fn sync_pull(
    State(app): State<App>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> HResult<impl IntoResponse> {
    let email = auth_email(&app, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "unauthorized".to_string()))?;
    let since: i64 = params.get("since").and_then(|s| s.parse().ok()).unwrap_or(0);
    let rows: Vec<(String, SqlJson<Value>, i64, bool)> = sqlx::query_as(
            "SELECT key, value, version, deleted FROM sync_entries WHERE email = $1 AND version > $2 ORDER BY version",
        )
        .bind(&email)
        .bind(since)
        .fetch_all(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    let rev: (i64,) = sqlx::query_as("SELECT revision FROM sync_revision WHERE email = $1")
        .bind(&email)
        .fetch_one(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    let items: Vec<Value> = rows
        .into_iter()
        .map(|(key, value, version, deleted)| {
            serde_json::json!({"key": key, "value": value.0, "version": version, "deleted": deleted})
        })
        .collect();
    Ok((StatusCode::OK, Json(PullResponse { revision: rev.0, resync: false, items })).into_response())
}

async fn sync_push(
    State(app): State<App>,
    headers: HeaderMap,
    Json(req): Json<PushRequest>,
) -> HResult<impl IntoResponse> {
    let email = auth_email(&app, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "unauthorized".to_string()))?;
    let mut conflicts = Vec::new();
    let mut applied = 0i64;
    for item in req.items {
        let existing: Option<(i64, SqlJson<Value>)> = sqlx::query_as(
            "SELECT version, value FROM sync_entries WHERE email = $1 AND key = $2",
        )
        .bind(&email)
        .bind(&item.key)
        .fetch_optional(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
        if let Some((version, value)) = existing {
            if version > item.version {
                conflicts.push(serde_json::json!({"key": item.key, "value": value.0, "version": version}));
                continue;
            }
        }
        applied += 1;
        sqlx::query(
            "INSERT INTO sync_entries (email, key, value, version, deleted) VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (email, key) DO UPDATE SET value = EXCLUDED.value, version = EXCLUDED.version, deleted = EXCLUDED.deleted",
        )
        .bind(&email)
        .bind(&item.key)
        .bind(SqlJson(&item.value))
        .bind(applied)
        .bind(item.deleted)
        .execute(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    }
    if applied > 0 {
        sqlx::query("UPDATE sync_revision SET revision = revision + $1 WHERE email = $2")
            .bind(applied)
            .bind(&email)
            .execute(&app.pool)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    }
    let (rev,) = sqlx::query_as::<_, (i64,)>("SELECT revision FROM sync_revision WHERE email = $1")
        .bind(&email)
        .fetch_one(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    Ok((StatusCode::OK, Json(PushResponse { revision: rev, conflicts })).into_response())
}

async fn sync_events(State(app): State<App>, headers: HeaderMap) -> HResult<impl IntoResponse> {
    let email = auth_email(&app, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "unauthorized".to_string()))?;
    let rev: (i64,) = sqlx::query_as("SELECT revision FROM sync_revision WHERE email = $1")
        .bind(&email)
        .fetch_one(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    let body = axum::body::Body::from_stream(
        futures_util::stream::once(async move {
            Ok::<_, std::convert::Infallible>(axum::body::Bytes::from(format!("data: {{\"revision\":{}}}\n\n", rev.0)))
        }),
    );
    Ok((
        StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
        body,
    )
        .into_response())
}

// ── /me ──

async fn me(State(app): State<App>, headers: HeaderMap) -> HResult<impl IntoResponse> {
    let email = auth_email(&app, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "unauthorized".to_string()))?;
    let (is_pro, entitlements) = membership_entitlements(&app, &email).await?;
    Ok((
        StatusCode::OK,
        Json(MeResponse {
            email,
            nickname: String::new(),
            plan: if is_pro { "pro" } else { "free" }.to_string(),
            status: "active".to_string(),
            entitlements,
            current_plan: Some(
                if is_pro {
                    serde_json::json!({"planCode": "pro", "planName": "Pro"})
                } else {
                    serde_json::json!({"planCode": "free", "planName": "Free"})
                },
            ),
        }),
    )
        .into_response())
}

// ── Devices ──

async fn list_devices(State(app): State<App>, headers: HeaderMap) -> HResult<impl IntoResponse> {
    let email = auth_email(&app, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "unauthorized".to_string()))?;
    let rows: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
            "SELECT id::text, device_id, name, platform, created_at::text, last_seen::text FROM devices WHERE email = $1 ORDER BY created_at",
        )
        .bind(&email)
        .fetch_all(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    let items: Vec<DeviceDto> = rows
        .into_iter()
        .map(|(id, device_id, name, platform, created_at, last_seen)| DeviceDto {
            id,
            device_id,
            name,
            platform,
            created_at,
            last_seen,
            is_online: true,
        })
        .collect();
    Ok((StatusCode::OK, Json(serde_json::json!({"devices": items}))).into_response())
}

async fn patch_current_device(
    State(app): State<App>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> HResult<impl IntoResponse> {
    let email = auth_email(&app, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "unauthorized".to_string()))?;
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    let row = sqlx::query_as::<_, (String,)>("SELECT device_id FROM sessions WHERE access_token = $1")
        .bind(token)
        .fetch_optional(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?
        .map(|r| r.0)
        .unwrap_or_default();
    let device_id = row;
    if device_id.is_empty() {
        return Ok((StatusCode::NOT_FOUND, Json(serde_json::json!({"code": "device_not_found"}))).into_response());
    }
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    sqlx::query("UPDATE devices SET name = $1, last_seen = now() WHERE email = $2 AND device_id = $3")
        .bind(&name)
        .bind(&email)
        .bind(&device_id)
        .execute(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

mod billing;

#[tokio::main]
async fn main() {
    let database_url = std::env::var("CASCADE_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres@127.0.0.1:5432/cascade".to_string());
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("cannot connect to database — is PostgreSQL running?");
    sqlx::query(MIGRATIONS)
        .execute(&pool)
        .await
        .expect("migration failed");
    println!("Cascade server on http://127.0.0.1:17800 (postgres ready)");

    let app = App { pool };
    let app = Router::new()
        .route("/api/v1/auth/register", post(register))
        .route("/api/v1/auth/code/send", post(send_code))
        .route("/api/v1/auth/code/verify", post(verify_code))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/me", get(me))
        .route("/api/v1/devices", get(list_devices))
        .route("/api/v1/devices/current", patch(patch_current_device))
        .route("/api/v1/sync/items", get(sync_pull).put(sync_push))
        .route("/api/v1/sync/events", get(sync_events))
        .merge(billing::routes())
        .with_state(app);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:17800").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
