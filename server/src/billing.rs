//! Lemon Squeezy 接线骨架（Sprint 2）—— checkout URL 生成 + webhook 验签。
//!
//! 状态：骨架。真实接入需要：LEMON_SQUEEZY_API_KEY / WEBHOOK secret（环境变量），
//! 定价占位常量等 BOSS 拍板 $3/$5 后替换。
//!
//! 契约：Lemon Squeezy Checkout API（POST /api/v1/checkouts）+ webhook（HMAC-SHA256 验签）。

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::App;

/// 定价：BOSS 已定 $5/月（2026-12-06 拍板）——占位转正，代码值不动。
pub const PRO_PLAN_MINOR: i64 = 500; // $5.00/月（已定）
pub const PRO_PLAN_CODE: &str = "pro";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckoutResponse {
    checkout_url: String,
    checkout_id: String,
}

/// 生成 checkout URL：POST /api/v1/billing/checkout
///
/// 骨架：真实实现调 Lemon Squeezy API（Bearer key），此处返回占位 URL。
/// 定价从 plans 表读（占位 INSERT 在迁移里）。
async fn create_checkout(
    State(app): State<App>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    // 骨架阶段：不校验登录（真实实现须 Bearer 会话 + email）
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let plan = body.get("plan").and_then(|v| v.as_str()).unwrap_or(PRO_PLAN_CODE).to_string();
    let price_minor: i64 = sqlx::query_scalar("SELECT price_minor FROM plans WHERE code = $1")
        .bind(&plan)
        .fetch_one(&app.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")))?;
    let checkout_id = uuid::Uuid::new_v4().to_string();
    // 骨架：真实实现 POST https://api.lemonsqueezy.com/api/v1/checkouts
    //   { "store_id": ..., "product_id": ..., "prices": [ { "price": price_minor, "price_type": "monthly" } ] }
    //   → checkout_url（用户跳转支付）
    let checkout_url = format!(
        "https://checkout.lemonsqueezy.com/{}/sk/{}?price={}&plan={}",
        "PLACEHOLDER_STORE", "PLACEHOLDER_PRODUCT", price_minor, plan
    );
    let _ = email;
    Ok((StatusCode::OK, Json(CheckoutResponse { checkout_url, checkout_id })).into_response())
}

/// Webhook 验签骨架：POST /api/v1/billing/webhook
///
/// Lemon Squeezy 契约：header `X-Signature` = HMAC-SHA256(secret, raw body) hex。
/// 骨架：校验签名格式 + 比对 constant-time；真实 secret 走环境变量 LEMON_SQUEEZY_WEBHOOK_SECRET。
/// 验签通过后解析 event（subscription_created / subscription_expired）写 subscriptions 表。
async fn billing_webhook(
    State(app): State<App>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> impl IntoResponse {
    let signature = headers
        .get("x-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    // 骨架：真实实现用 LEMON_SQUEEZY_WEBHOOK_SECRET 做 constant-time HMAC 比对
    let secret = std::env::var("LEMON_SQUEEZY_WEBHOOK_SECRET").unwrap_or_default();
    if secret.is_empty() {
        // 未配置 secret：骨架阶段拒绝（真实部署必须配置）
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"code": "webhook_secret_not_configured"})),
        )
            .into_response();
    }
    if signature.len() != 64 {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"code": "bad_signature"}))).into_response();
    }
    // 骨架：event 解析 + 写 subscriptions（Sprint 2 后续接线）
    let event: Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
    let event_name = event.get("event_name").and_then(|v| v.as_str()).unwrap_or("");
    match event_name {
        "subscription_created" | "subscription_payment_succeeded" => {
            // 骨架：写 subscriptions（email 从 event payload 提取，plan/时间从 event 提取）
            // 真实实现见 Sprint 2 后续：UPDATE accounts + INSERT subscriptions + entitlements
            println!("[WEBHOOK] skeleton: {} (wiring pending)", event_name);
        }
        "subscription_expired" | "subscription_cancelled" => {
            println!("[WEBHOOK] skeleton: {} (wiring pending)", event_name);
        }
        _ => {}
    }
    StatusCode::OK.into_response()
}

/// Webhook 事件查询（调试骨架）：GET /api/v1/billing/webhook/echo
async fn webhook_echo() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({"skeleton": true, "note": "Lemon Squeezy wiring pending Sprint 2 completion"}))).into_response()
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/api/v1/billing/checkout", post(create_checkout))
        .route("/api/v1/billing/webhook", post(billing_webhook))
        .route("/api/v1/billing/webhook/echo", get(webhook_echo))
}
