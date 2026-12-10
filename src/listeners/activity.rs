use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::activity;
use crate::models::{ApiKey, ExchangeRate, ExchangeRateFetch, User};

#[listener(at_dispatch)]
pub async fn record_api_key_created(event: Event<Created<ApiKey>>) -> laravel::Result<()> {
    activity::record_created(&event.model).await
}

#[listener(at_dispatch)]
pub async fn record_api_key_updated(event: Event<Updated<ApiKey>>) -> laravel::Result<()> {
    activity::record_updated(&event.model, &event.changes).await
}

#[listener(at_dispatch)]
pub async fn record_api_key_deleted(event: Event<Deleted<ApiKey>>) -> laravel::Result<()> {
    activity::record_deleted(&event.model).await
}

#[listener(at_dispatch)]
pub async fn record_user_created(event: Event<Created<User>>) -> laravel::Result<()> {
    activity::record_created(&event.model).await
}

#[listener(at_dispatch)]
pub async fn record_user_updated(event: Event<Updated<User>>) -> laravel::Result<()> {
    activity::record_updated(&event.model, &event.changes).await
}

#[listener(at_dispatch)]
pub async fn record_user_deleted(event: Event<Deleted<User>>) -> laravel::Result<()> {
    activity::record_deleted(&event.model).await
}

#[listener(at_dispatch)]
pub async fn record_exchange_rate_created(
    event: Event<Created<ExchangeRate>>,
) -> laravel::Result<()> {
    activity::record_created(&event.model).await
}

#[listener(at_dispatch)]
pub async fn record_exchange_rate_updated(
    event: Event<Updated<ExchangeRate>>,
) -> laravel::Result<()> {
    activity::record_updated(&event.model, &event.changes).await
}

#[listener(at_dispatch)]
pub async fn record_exchange_rate_deleted(
    event: Event<Deleted<ExchangeRate>>,
) -> laravel::Result<()> {
    activity::record_deleted(&event.model).await
}

#[listener(at_dispatch)]
pub async fn record_fetch_created(event: Event<Created<ExchangeRateFetch>>) -> laravel::Result<()> {
    activity::record_created(&event.model).await
}

#[listener(at_dispatch)]
pub async fn record_fetch_updated(event: Event<Updated<ExchangeRateFetch>>) -> laravel::Result<()> {
    activity::record_updated(&event.model, &event.changes).await
}

#[listener(at_dispatch)]
pub async fn record_fetch_deleted(event: Event<Deleted<ExchangeRateFetch>>) -> laravel::Result<()> {
    activity::record_deleted(&event.model).await
}
