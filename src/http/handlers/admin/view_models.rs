use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{ActivityLog, ApiKey, ExchangeRate, ExchangeRateFetch, User};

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

#[derive(Serialize)]
pub struct ActivityRow {
    pub id: i64,
    pub event: String,
    pub event_label: String,
    pub subject_type: String,
    pub subject_label: String,
    pub subject_id: String,
    pub causer: String,
    pub created_at: String,
    pub summary: String,
    pub changes: Vec<ActivityChange>,
}

#[derive(Serialize)]
pub struct ActivityChange {
    pub column: String,
    pub old: String,
    pub new: String,
    pub redacted: bool,
}

impl From<ActivityLog> for ActivityRow {
    fn from(log: ActivityLog) -> Self {
        let changes: Vec<ActivityChange> = log
            .properties
            .get("changes")
            .and_then(|changes| changes.as_object())
            .map(|changes| {
                changes
                    .iter()
                    .map(|(column, entry)| ActivityChange {
                        column: column.clone(),
                        old: json_text(entry.get("old")),
                        new: json_text(entry.get("new")),
                        redacted: entry
                            .get("redacted")
                            .and_then(|redacted| redacted.as_bool())
                            .unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default();

        let summary = summary(&changes);

        Self {
            id: log.id,
            event: log.event.clone(),
            event_label: event_label(&log.event),
            subject_type: subject_label(&log.subject_type),
            subject_label: log
                .subject_label
                .clone()
                .unwrap_or_else(|| format!("#{}", log.subject_id)),
            subject_id: log.subject_id,
            causer: log
                .causer_name
                .clone()
                .unwrap_or_else(|| "Sistema".to_owned()),
            created_at: log.created_at.to_string(),
            summary,
            changes,
        }
    }
}

fn event_label(event: &str) -> String {
    match event {
        "created" => "Creado",
        "updated" => "Actualizado",
        "deleted" => "Eliminado",
        other => other,
    }
    .to_owned()
}

fn subject_label(kind: &str) -> String {
    match kind {
        "api_key" => "API key",
        "user" => "Usuario",
        "exchange_rate" => "Tasa",
        "exchange_rate_fetch" => "Sincronización",
        other => other,
    }
    .to_owned()
}

fn summary(changes: &[ActivityChange]) -> String {
    if changes.is_empty() {
        return "Sin cambios registrados".to_owned();
    }

    let mut columns: Vec<&str> = changes
        .iter()
        .take(3)
        .map(|change| change.column.as_str())
        .collect();

    if changes.len() > 3 {
        columns.push("…");
    }

    columns.join(", ")
}

fn json_text(value: Option<&serde_json::Value>) -> String {
    match value {
        None | Some(serde_json::Value::Null) => "—".to_owned(),
        Some(serde_json::Value::String(text)) => text.clone(),
        Some(value) => value.to_string(),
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
