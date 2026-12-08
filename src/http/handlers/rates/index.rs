use laravel::http::{Request, Response, StatusCode};
use serde_json::json;

use crate::bcv::repository;
use crate::config::Bcv;
use crate::http::error::json_error;

use super::{ensure_read, json_ok, rate_json};

pub async fn index(request: Request) -> laravel::Result<Response> {
    if let Err(response) = ensure_read(&request) {
        return Ok(response);
    }

    let config = laravel::config();
    let bcv = config.section::<Bcv>();
    let generated_at: laravel::time::Timestamp = laravel::now().into();
    let rates = repository::latest_rates().await?;

    if rates.is_empty() {
        return Ok(json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "rates_unavailable",
            "No hay tasas disponibles. Intenta más tarde.",
        ));
    }

    let data: Vec<_> = rates
        .iter()
        .map(|rate| rate_json(rate, bcv.stale_after_hours))
        .collect();

    Ok(json_ok(json!({
        "data": data,
        "meta": {
            "source": "bcv",
            "source_url": &bcv.url,
            "stale_after_hours": bcv.stale_after_hours,
            "generated_at": generated_at.to_string(),
        }
    })))
}
