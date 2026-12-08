use laravel::auth::Authenticated;
use laravel::view::{View, data, view};

use crate::bcv::repository;
use crate::config::Bcv;
use crate::models::{ApiKey, User};

use super::{ApiKeyRow, FetchRow, RateRow};

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let keys = ApiKey::query()
        .order_by(ApiKey::created_at.desc())
        .get()
        .await?;

    let active_keys = keys.iter().filter(|key| key.is_active()).count();
    let recent_keys: Vec<ApiKeyRow> = keys.iter().take(5).map(ApiKeyRow::from).collect();

    let config = laravel::config();
    let bcv = config.section::<Bcv>();
    let rates: Vec<RateRow> = repository::latest_rates()
        .await?
        .iter()
        .map(|rate| RateRow::from_rate(rate, bcv.stale_after_hours))
        .collect();

    let last_fetch = repository::last_attempt().await?;
    let last_success = repository::last_successful_fetch().await?;
    let last_fetch = last_fetch.as_ref().map(FetchRow::from);
    let last_success = last_success.as_ref().map(FetchRow::from);

    Ok(view(
        "admin.dashboard",
        data! {
            admin_name => user.name.clone(),
            active => "dashboard",
            active_keys,
            recent_keys,
            rates,
            last_fetch,
            last_success,
        },
    ))
}
