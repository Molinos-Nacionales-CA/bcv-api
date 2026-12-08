use crate::models::{ExchangeRate, ExchangeRateFetch};

use super::SUPPORTED;

pub async fn latest_for(currency_code: &str) -> laravel::Result<Option<ExchangeRate>> {
    ExchangeRate::query()
        .filter(ExchangeRate::currency_code.eq(currency_code))
        .order_by(ExchangeRate::rate_date.desc())
        .first()
        .await
}

pub async fn latest_rates() -> laravel::Result<Vec<ExchangeRate>> {
    let mut rates = Vec::new();

    for (currency_code, _) in SUPPORTED {
        if let Some(rate) = latest_for(currency_code).await? {
            rates.push(rate);
        }
    }

    Ok(rates)
}

pub async fn latest_fetches(limit: i64) -> laravel::Result<Vec<ExchangeRateFetch>> {
    let mut fetches = ExchangeRateFetch::query()
        .order_by(ExchangeRateFetch::started_at.desc())
        .get()
        .await?;

    fetches.truncate(limit.max(0) as usize);

    Ok(fetches)
}

pub async fn last_attempt() -> laravel::Result<Option<ExchangeRateFetch>> {
    ExchangeRateFetch::query()
        .order_by(ExchangeRateFetch::started_at.desc())
        .first()
        .await
}

pub async fn last_successful_fetch() -> laravel::Result<Option<ExchangeRateFetch>> {
    ExchangeRateFetch::query()
        .filter(ExchangeRateFetch::status.eq("success"))
        .order_by(ExchangeRateFetch::started_at.desc())
        .first()
        .await
}
