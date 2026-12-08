use laravel::http::{Request, Response, StatusCode};
use serde_json::json;

use crate::bcv::{SUPPORTED, repository};
use crate::config::Bcv;
use crate::http::error::json_error;

use super::{ensure_read, json_ok, rate_json};

pub async fn show(request: Request) -> laravel::Result<Response> {
    if let Err(response) = ensure_read(&request) {
        return Ok(response);
    }

    let Some(currency) = request.route("currency") else {
        return Ok(json_error(
            StatusCode::BAD_REQUEST,
            "missing_currency",
            "Indica una moneda: USD, EUR, CNY, TRY o RUB.",
        ));
    };

    let currency = currency.to_uppercase();

    if !SUPPORTED.iter().any(|(code, _)| *code == currency.as_str()) {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "currency_not_supported",
            "La moneda no está soportada.",
        ));
    }

    let Some(rate) = repository::latest_for(&currency).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "rate_not_found",
            "No hay una tasa disponible para esa moneda.",
        ));
    };

    let config = laravel::config();
    let bcv = config.section::<Bcv>();

    Ok(json_ok(json!({
        "data": rate_json(&rate, bcv.stale_after_hours),
    })))
}
