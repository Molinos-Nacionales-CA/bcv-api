use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::{View, data, view};

use crate::bcv::{repository, sync};
use crate::config::Bcv;
use crate::models::User;

use super::{FetchRow, RateRow};

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let config = laravel::config();
    let bcv = config.section::<Bcv>();

    let rates: Vec<RateRow> = repository::latest_rates()
        .await?
        .iter()
        .map(|rate| RateRow::from_rate(rate, bcv.stale_after_hours))
        .collect();

    let fetches: Vec<FetchRow> = repository::latest_fetches(20)
        .await?
        .iter()
        .map(FetchRow::from)
        .collect();

    let last_fetch = repository::last_attempt().await?;
    let last_success = repository::last_successful_fetch().await?;

    Ok(view(
        "admin.status",
        data! {
            admin_name => user.name.clone(),
            active => "status",
            rates,
            fetches,
            last_fetch => last_fetch.as_ref().map(FetchRow::from),
            last_success => last_success.as_ref().map(FetchRow::from),
        },
    ))
}

pub async fn refresh(_user: Authenticated<User>) -> laravel::Result<Redirect> {
    match sync::sync_locked().await? {
        Some(result) => Ok(Redirect::to("/admin/status").with("status", result.summary())),
        None => Ok(Redirect::to("/admin/status")
            .with("status", "Ya hay una actualización del BCV en curso.")),
    }
}
