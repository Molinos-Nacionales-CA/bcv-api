use laravel::http::{Json, Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use serde_json::json;

use crate::bcv::sync;
use crate::http::error::json_error;
use crate::models::ApiKey;

use super::ensure_refresh;

pub async fn refresh(request: Request) -> laravel::Result<Response> {
    if let Err(response) = ensure_refresh(&request) {
        return Ok(response);
    }

    if let Some(key) = request.extension::<ApiKey>() {
        rate_limit::attempt(&format!("api-key-refresh:{}", key.id), Limit::per_minute(5)).await??;
    }

    let result = laravel::cache::lock("bcv-sync", 5.minutes())?
        .get(|| async { sync::sync().await })
        .await?;

    let Some(result) = result else {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "sync_in_progress",
            "Ya hay una actualización en curso.",
        ));
    };

    let status = if result.status == "failed" {
        StatusCode::BAD_GATEWAY
    } else {
        StatusCode::OK
    };

    Ok((status, Json(json!({ "data": result }))).into_response())
}
