use laravel::http::{Request, Response};
use serde_json::json;

use crate::bcv::repository;
use crate::config::Bcv;

use super::{ensure_read, json_ok, rate_json};

pub async fn status(request: Request) -> laravel::Result<Response> {
    if let Err(response) = ensure_read(&request) {
        return Ok(response);
    }

    let config = laravel::config();
    let bcv = config.section::<Bcv>();
    let rates = repository::latest_rates().await?;
    let last_success = repository::last_successful_fetch().await?;
    let last_attempt = repository::last_attempt().await?;

    let last_successful_fetch_at = last_success
        .as_ref()
        .map(|fetch| fetch.finished_at.unwrap_or(fetch.started_at).to_string());

    let last_attempt = last_attempt.as_ref().map(|fetch| {
        json!({
            "status": &fetch.status,
            "started_at": fetch.started_at.to_string(),
            "finished_at": fetch.finished_at.map(|finished_at| finished_at.to_string()),
            "duration_ms": fetch.duration_ms,
            "error": &fetch.error,
        })
    });

    let rates: Vec<_> = rates
        .iter()
        .map(|rate| rate_json(rate, bcv.stale_after_hours))
        .collect();

    Ok(json_ok(json!({
        "data": {
            "last_successful_fetch_at": last_successful_fetch_at,
            "last_attempt": last_attempt,
            "rates": rates,
        }
    })))
}
