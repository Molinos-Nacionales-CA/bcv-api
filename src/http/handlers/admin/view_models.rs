use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{ApiKey, ExchangeRate, ExchangeRateFetch, User};

#[derive(Serialize)]
pub struct ApiKeyRow {
    pub id: i64,
    pub name: String,
    pub display_key: String,
    pub scopes: String,
    pub last_used: String,
    pub expires: String,
    pub status: String,
    pub can_delete: bool,
}

impl From<&ApiKey> for ApiKeyRow {
    fn from(key: &ApiKey) -> Self {
        Self {
            id: key.id,
            name: key.name.clone(),
            display_key: key.display_key(),
            scopes: key.scopes_label(),
            last_used: timestamp(key.last_used_at),
            expires: timestamp_or(key.expires_at, "Nunca"),
            status: key.status().to_owned(),
            can_delete: key.is_revoked(),
        }
    }
}

#[derive(Serialize)]
pub struct ApiKeyDetail {
    pub id: i64,
    pub name: String,
    pub display_key: String,
    pub scopes: String,
    pub created_at: String,
    pub last_used_at: String,
    pub last_used_ip: String,
    pub expires_at: String,
    pub revoked_at: String,
    pub rotated_at: String,
    pub status: String,
}

impl From<&ApiKey> for ApiKeyDetail {
    fn from(key: &ApiKey) -> Self {
        Self {
            id: key.id,
            name: key.name.clone(),
            display_key: key.display_key(),
            scopes: key.scopes_label(),
            created_at: key.created_at.to_string(),
            last_used_at: timestamp_or(key.last_used_at, "Nunca"),
            last_used_ip: key.last_used_ip.clone().unwrap_or_else(|| "—".to_owned()),
            expires_at: timestamp_or(key.expires_at, "Nunca"),
            revoked_at: timestamp_or(key.revoked_at, "—"),
            rotated_at: timestamp_or(key.rotated_at, "—"),
            status: key.status().to_owned(),
        }
    }
}

#[derive(Serialize)]
pub struct RateRow {
    pub currency_code: String,
    pub rate: String,
    pub rate_date: String,
    pub fetched_at: String,
    pub is_stale: bool,
}

impl RateRow {
    pub fn from_rate(rate: &ExchangeRate, stale_after_hours: i64) -> Self {
        Self {
            currency_code: rate.currency_code.clone(),
            rate: rate.rate_string(),
            rate_date: rate.rate_date.to_string(),
            fetched_at: rate.fetched_at.to_string(),
            is_stale: rate.is_stale(stale_after_hours),
        }
    }
}

#[derive(Serialize)]
pub struct FetchRow {
    pub status: String,
    pub source_date: String,
    pub started_at: String,
    pub duration: String,
    pub error: String,
}

impl From<&ExchangeRateFetch> for FetchRow {
    fn from(fetch: &ExchangeRateFetch) -> Self {
        Self {
            status: fetch.status.clone(),
            source_date: fetch
                .source_date
                .map(|date| date.to_string())
                .unwrap_or_else(|| "—".to_owned()),
            started_at: fetch.started_at.to_string(),
            duration: fetch
                .duration_ms
                .map(|duration| format!("{duration} ms"))
                .unwrap_or_else(|| "—".to_owned()),
            error: fetch.error.clone().unwrap_or_else(|| "—".to_owned()),
        }
    }
}

#[derive(Serialize)]
pub struct UserRow {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub active: bool,
    pub is_self: bool,
    pub can_toggle: bool,
    pub can_delete: bool,
    pub created_at: String,
}

impl UserRow {
    pub fn from_user(user: &User, current_id: i64, active_count: u64) -> Self {
        let is_self = user.id == current_id;
        let last_active = user.active && active_count <= 1;

        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            active: user.active,
            is_self,
            can_toggle: !is_self && !last_active,
            can_delete: !is_self && !last_active,
            created_at: user.created_at.to_string(),
        }
    }
}

#[derive(Serialize)]
pub struct UserFormView {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub active: bool,
}

impl From<&User> for UserFormView {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            active: user.active,
        }
    }
}

fn timestamp(value: Option<Timestamp>) -> String {
    timestamp_or(value, "—")
}

fn timestamp_or(value: Option<Timestamp>, fallback: &str) -> String {
    value
        .map(|timestamp| timestamp.to_string())
        .unwrap_or_else(|| fallback.to_owned())
}
