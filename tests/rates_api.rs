use app::auth::api_key;
use app::models::{ApiKey, ExchangeRate};
use laravel::model::create;
use laravel::testing::prelude::*;

fn bcv_page(date: &str) -> String {
    format!(
        r#"<html><body>
            <span property="dc:date" content="{date}T00:00:00-04:00" class="date-display-single">{date}</span>
            <div id="dolar"><strong class="strong-tb">936,96040000</strong></div>
            <div id="euro"><strong class="strong-tb">1.017,39845034</strong></div>
            <div id="yuan"><strong class="strong-tb">140,56655064</strong></div>
            <div id="lira"><strong class="strong-tb">18,36933771</strong></div>
            <div id="rublo"><strong class="strong-tb">11,26835574</strong></div>
        </body></html>"#
    )
}

async fn key_with_scopes(name: &str, scopes: &str) -> (ApiKey, String) {
    let generated = api_key::generate();

    let key = create!(ApiKey {
        name: name,
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: scopes,
    })
    .await
    .expect("the API key should be created");

    (key, generated.plaintext)
}

#[laravel::test]
async fn rejects_requests_without_an_api_key(app: Application) {
    app.get("/api/v1/rates").await.assert_unauthorized();
}

#[laravel::test]
async fn returns_the_latest_rates(app: Application) -> laravel::Result<()> {
    let (_key, plaintext) = key_with_scopes("test", api_key::SCOPE_READ).await;

    create!(ExchangeRate {
        currency_code: "USD",
        rate: "936.9604"
            .parse::<laravel::numeric::Decimal>()
            .expect("valid decimal"),
        rate_date: laravel::time::today(),
        source: "bcv",
        fetched_at: laravel::now(),
    })
    .await?;

    app.get("/api/v1/rates")
        .header("x-api-key", &plaintext)
        .await
        .assert_ok()
        .assert_json(json!({
            "data": [{
                "currency_code": "USD",
                "rate": "936.96040000",
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn rejects_an_unknown_currency(app: Application) {
    let (_key, plaintext) = key_with_scopes("test", api_key::SCOPE_READ).await;

    app.get("/api/v1/rates/GBP")
        .header("x-api-key", &plaintext)
        .await
        .assert_not_found()
        .assert_json(json!({ "code": "currency_not_supported" }));
}

#[laravel::test]
async fn an_expired_key_is_rejected(app: Application) -> laravel::Result<()> {
    use laravel::time::ToSpan;

    let generated = api_key::generate();

    create!(ApiKey {
        name: "expired",
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: api_key::SCOPE_READ,
        expires_at: Some(laravel::time::Timestamp::from(laravel::now() - 1.days())),
    })
    .await?;

    app.get("/api/v1/rates")
        .header("x-api-key", &generated.plaintext)
        .await
        .assert_forbidden()
        .assert_json(json!({ "code": "api_key_expired" }));

    Ok(())
}

#[laravel::test]
async fn a_read_key_cannot_refresh(app: Application) {
    let (_key, plaintext) = key_with_scopes("read-only", api_key::SCOPE_READ).await;

    app.post("/api/v1/rates/refresh")
        .header("x-api-key", &plaintext)
        .await
        .assert_forbidden()
        .assert_json(json!({ "code": "insufficient_scope" }));
}

#[laravel::test]
async fn a_refresh_key_updates_the_rates(app: Application) -> laravel::Result<()> {
    let today = laravel::time::today().to_string();
    let _http = laravel::http::client::fake().with("bcv.org.ve/*", bcv_page(&today));
    let (_key, plaintext) = key_with_scopes("refresher", api_key::SCOPE_REFRESH).await;

    app.post("/api/v1/rates/refresh")
        .header("x-api-key", &plaintext)
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "ok": true, "status": "success" } }));

    app.assert_database_count("exchange_rates", 5).await;

    Ok(())
}

#[laravel::test]
async fn a_failed_refresh_keeps_the_previous_rate(app: Application) -> laravel::Result<()> {
    let _http = laravel::http::client::fake().with("bcv.org.ve/*", 500);
    let (_key, plaintext) = key_with_scopes("refresher", "rates:read,rates:refresh").await;

    create!(ExchangeRate {
        currency_code: "USD",
        rate: "936.9604"
            .parse::<laravel::numeric::Decimal>()
            .expect("valid decimal"),
        rate_date: laravel::time::today(),
        source: "bcv",
        fetched_at: laravel::now(),
    })
    .await?;

    app.post("/api/v1/rates/refresh")
        .header("x-api-key", &plaintext)
        .await
        .assert_status(502)
        .assert_json(json!({ "data": { "ok": false, "status": "failed" } }));

    app.get("/api/v1/rates/USD")
        .header("x-api-key", &plaintext)
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "rate": "936.96040000" } }));

    Ok(())
}
