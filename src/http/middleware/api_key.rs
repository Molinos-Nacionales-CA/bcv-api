use laravel::http::{Middleware, Next, Request, Response, StatusCode};
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;

use crate::auth::api_key;
use crate::http::error::json_error;
use crate::models::ApiKey;

pub struct RequireApiKey;

impl Middleware for RequireApiKey {
    async fn handle(&self, mut request: Request, next: Next) -> laravel::Result<Response> {
        let raw = request
            .header("x-api-key")
            .map(str::to_owned)
            .or_else(|| request.bearer_token().map(str::to_owned));

        let Some(raw) = raw else {
            return Ok(json_error(
                StatusCode::UNAUTHORIZED,
                "missing_api_key",
                "Falta la cabecera X-API-Key.",
            ));
        };

        let hash = api_key::hash(&raw);

        let Some(mut key) = ApiKey::first_where(ApiKey::key_hash.eq(&hash)).await? else {
            return Ok(json_error(
                StatusCode::UNAUTHORIZED,
                "invalid_api_key",
                "La API key no es válida.",
            ));
        };

        if key.is_revoked() {
            return Ok(json_error(
                StatusCode::UNAUTHORIZED,
                "invalid_api_key",
                "La API key fue revocada.",
            ));
        }

        if key.is_expired() {
            return Ok(json_error(
                StatusCode::FORBIDDEN,
                "api_key_expired",
                "La API key expiró.",
            ));
        }

        rate_limit::attempt(&format!("api-key:{}", key.id), Limit::per_minute(120)).await??;

        let request_key = key.clone();

        let cutoff: laravel::time::Timestamp = (laravel::now() - 60.seconds()).into();

        if key
            .last_used_at
            .is_none_or(|last_used_at| last_used_at < cutoff)
        {
            key.update()
                .last_used_at(laravel::now())
                .last_used_ip(request.ip().to_string())
                .await?;
        }

        request.extensions_mut().insert(request_key);

        Ok(next.run(request).await)
    }
}
