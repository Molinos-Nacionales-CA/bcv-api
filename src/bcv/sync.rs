use std::time::Instant;

use laravel::model::create;
use laravel::time::ToSpan;
use serde::Serialize;

use crate::models::{ExchangeRate, ExchangeRateFetch};

use super::client;
use super::parser::{self, ParsedPage};
use super::repository;

#[derive(Debug, Clone, Serialize)]
pub struct RateResult {
    pub currency_code: String,
    pub rate: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncResult {
    pub ok: bool,
    pub status: String,
    pub source_date: Option<String>,
    pub duration_ms: i64,
    pub rates: Vec<RateResult>,
    pub error: Option<String>,
}

impl SyncResult {
    pub fn summary(&self) -> String {
        match self.status.as_str() {
            "success" => format!("Tasas actualizadas ({} monedas).", self.rates.len()),
            "partial" => "Actualización parcial: faltan monedas en la página del BCV.".to_owned(),
            _ => format!(
                "No se pudo actualizar el BCV: {}",
                self.error.as_deref().unwrap_or("error desconocido")
            ),
        }
    }
}

/// Ejecuta la sincronización si no hay otra en curso.
///
/// El lock vive en el cache compartido, de modo que el panel, el comando y el
/// worker no consultan el BCV al mismo tiempo.
pub async fn sync_locked() -> laravel::Result<Option<SyncResult>> {
    laravel::cache::lock("bcv-sync", 5.minutes())?
        .get(|| async { sync().await })
        .await
}

pub async fn sync() -> laravel::Result<SyncResult> {
    let started_at: laravel::time::Timestamp = laravel::now().into();
    let clock = Instant::now();

    let html = match client::fetch_html().await {
        Ok(html) => html,
        Err(error) => {
            return record_failure(started_at, clock, error.to_string()).await;
        }
    };

    let page = match parser::parse(&html) {
        Ok(page) => page,
        Err(error) => {
            return record_failure(started_at, clock, error.to_string()).await;
        }
    };

    save_page(started_at, clock, page).await
}

async fn save_page(
    started_at: laravel::time::Timestamp,
    clock: Instant,
    page: ParsedPage,
) -> laravel::Result<SyncResult> {
    let mut results = Vec::new();

    for parsed in page.rates {
        let latest = repository::latest_for(parsed.currency_code).await?;
        let rate_string = parsed.rate.with_scale(8).to_string();

        let status = match latest {
            Some(latest) if latest.rate_date > page.rate_date => "ignored",
            Some(mut latest)
                if latest.rate_date == page.rate_date && latest.rate == parsed.rate =>
            {
                latest.update().fetched_at(laravel::now()).await?;
                "unchanged"
            }
            Some(mut latest) if latest.rate_date == page.rate_date => {
                latest
                    .update()
                    .rate(parsed.rate.clone())
                    .fetched_at(laravel::now())
                    .await?;
                "updated"
            }
            _ => {
                create!(ExchangeRate {
                    currency_code: parsed.currency_code,
                    rate: parsed.rate.clone(),
                    rate_date: page.rate_date,
                    source: "bcv",
                    fetched_at: laravel::now(),
                })
                .await?;
                "created"
            }
        };

        results.push(RateResult {
            currency_code: parsed.currency_code.to_owned(),
            rate: Some(rate_string),
            status: status.to_owned(),
        });
    }

    for missing in &page.missing {
        results.push(RateResult {
            currency_code: (*missing).to_owned(),
            rate: None,
            status: "missing".to_owned(),
        });
    }

    let status = if page.missing.is_empty() {
        "success"
    } else {
        "partial"
    };

    let duration_ms = clock.elapsed().as_millis() as i64;
    let error = if page.missing.is_empty() {
        None
    } else {
        Some(format!(
            "faltan monedas en la página del BCV: {}",
            page.missing.join(", ")
        ))
    };

    create!(ExchangeRateFetch {
        status,
        source_date: Some(page.rate_date),
        started_at,
        finished_at: Some(laravel::now()),
        duration_ms: Some(duration_ms as i32),
        error: error.clone(),
    })
    .await?;

    Ok(SyncResult {
        ok: status == "success",
        status: status.to_owned(),
        source_date: Some(page.rate_date.to_string()),
        duration_ms,
        rates: results,
        error,
    })
}

async fn record_failure(
    started_at: laravel::time::Timestamp,
    clock: Instant,
    message: String,
) -> laravel::Result<SyncResult> {
    let duration_ms = clock.elapsed().as_millis() as i64;

    create!(ExchangeRateFetch {
        status: "failed",
        source_date: None,
        started_at,
        finished_at: Some(laravel::now()),
        duration_ms: Some(duration_ms as i32),
        error: Some(message.clone()),
    })
    .await?;

    Ok(SyncResult {
        ok: false,
        status: "failed".to_owned(),
        source_date: None,
        duration_ms,
        rates: Vec::new(),
        error: Some(message),
    })
}
