use laravel::http::{Request, Response, StatusCode};
use laravel::time::civil::Date;
use serde_json::json;

use crate::bcv::SUPPORTED;
use crate::config::Bcv;
use crate::http::error::json_error;
use crate::models::ExchangeRate;

use super::{ensure_read, json_ok, rate_json};

#[laravel::query]
pub struct HistoryQuery {
    pub from: Option<String>,
    pub to: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

pub async fn history(request: Request) -> laravel::Result<Response> {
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

    let query: HistoryQuery = request.query().await?;

    let from = match parse_date(query.from, "from") {
        Ok(value) => value,
        Err(response) => return Ok(response),
    };

    let to = match parse_date(query.to, "to") {
        Ok(value) => value,
        Err(response) => return Ok(response),
    };

    if let (Some(from), Some(to)) = (from, to)
        && from > to
    {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_error",
            "`from` no puede ser posterior a `to`.",
        ));
    }

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(30).clamp(1, 100);

    let mut base = ExchangeRate::query().filter(ExchangeRate::currency_code.eq(&currency));

    if let Some(from) = from {
        base = base.filter(ExchangeRate::rate_date.ge(from));
    }

    if let Some(to) = to {
        base = base.filter(ExchangeRate::rate_date.le(to));
    }

    let total = base.count().await?;
    let rows = base
        .order_by(ExchangeRate::rate_date.desc())
        .limit(per_page)
        .offset((page - 1) * per_page)
        .get()
        .await?;

    let config = laravel::config();
    let bcv = config.section::<Bcv>();
    let data: Vec<_> = rows
        .iter()
        .map(|rate| rate_json(rate, bcv.stale_after_hours))
        .collect();

    let last_page = total.div_ceil(per_page);

    Ok(json_ok(json!({
        "data": data,
        "meta": {
            "current_page": page,
            "per_page": per_page,
            "total": total,
            "last_page": last_page,
        }
    })))
}

fn parse_date(value: Option<String>, field: &str) -> Result<Option<Date>, Response> {
    let Some(value) = value else {
        return Ok(None);
    };

    let value = value.trim();

    if value.is_empty() {
        return Ok(None);
    }

    value.parse::<Date>().map(Some).map_err(|_| {
        json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_error",
            &format!("`{field}` debe tener formato YYYY-MM-DD."),
        )
    })
}
