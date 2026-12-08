mod history;
mod index;
mod refresh;
mod show;
mod status;

pub use history::history;
pub use index::index;
pub use refresh::refresh;
pub use show::show;
pub use status::status;

use laravel::http::{IntoResponse, Json, Request, Response, StatusCode};
use serde_json::{Value, json};

use crate::auth::api_key::{SCOPE_READ, SCOPE_REFRESH};
use crate::http::error::json_error;
use crate::models::{ApiKey, ExchangeRate};

pub(crate) fn ensure_scope(request: &Request, scope: &str) -> Result<(), Response> {
    let Some(key) = request.extension::<ApiKey>() else {
        return Err(json_error(
            StatusCode::UNAUTHORIZED,
            "missing_api_key",
            "Falta la API key.",
        ));
    };

    if key.can(scope) {
        return Ok(());
    }

    Err(json_error(
        StatusCode::FORBIDDEN,
        "insufficient_scope",
        &format!("La API key no tiene el permiso `{scope}`."),
    ))
}

pub(crate) fn ensure_read(request: &Request) -> Result<(), Response> {
    ensure_scope(request, SCOPE_READ)
}

pub(crate) fn ensure_refresh(request: &Request) -> Result<(), Response> {
    ensure_scope(request, SCOPE_REFRESH)
}

pub(crate) fn rate_json(rate: &ExchangeRate, stale_after_hours: i64) -> Value {
    json!({
        "currency_code": &rate.currency_code,
        "rate": rate.rate_string(),
        "rate_date": rate.rate_date.to_string(),
        "fetched_at": rate.fetched_at.to_string(),
        "is_stale": rate.is_stale(stale_after_hours),
    })
}

pub(crate) fn json_ok(value: Value) -> Response {
    Json(value).into_response()
}
