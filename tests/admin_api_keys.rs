use app::auth::api_key;
use app::models::{ApiKey, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn admin() -> User {
    create!(User {
        name: "Admin",
        email: "admin@example.com",
        password: "password",
    })
    .await
    .expect("the admin should be created")
}

#[laravel::test]
async fn an_admin_can_create_a_key_from_the_panel(app: Application) -> laravel::Result<()> {
    let user = admin().await;

    let response = app
        .post("/admin/api-keys")
        .acting_as(&user)
        .form([
            ("name", "monaca-web"),
            ("scope_read", "1"),
            ("expiration", "never"),
        ])
        .await;

    response
        .assert_redirect_contains("/admin/api-keys/")
        .assert_session_present("new_api_key");

    let stored = ApiKey::first_where(ApiKey::name.eq("monaca-web")).await?;

    let stored = stored.expect("the key should be stored");
    assert_eq!(stored.scopes, "rates:read");
    assert_eq!(stored.key_hash.len(), 64);
    assert!(!stored.key_hash.starts_with("bcv_"));
    assert!(stored.expires_at.is_none());

    Ok(())
}

#[laravel::test]
async fn the_keys_page_lists_the_created_key(app: Application) -> laravel::Result<()> {
    let user = admin().await;
    let generated = api_key::generate();

    create!(ApiKey {
        name: "aveiro-core",
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: "rates:read",
    })
    .await?;

    app.get("/admin/api-keys")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("aveiro-core")
        .assert_see("Lectura");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_revoke_and_delete_a_key(app: Application) -> laravel::Result<()> {
    let user = admin().await;
    let generated = api_key::generate();

    let key = create!(ApiKey {
        name: "temporal",
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: "rates:read",
    })
    .await?;

    app.post(format!("/admin/api-keys/{}/revoke", key.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/api-keys");

    let revoked = ApiKey::find_or_fail(key.id).await?;
    assert!(revoked.revoked_at.is_some());

    app.post(format!("/admin/api-keys/{}/delete", key.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/api-keys");

    app.assert_database_missing("api_keys", json!({ "id": key.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_revoked_key_is_rejected_by_the_api(app: Application) -> laravel::Result<()> {
    let user = admin().await;
    let generated = api_key::generate();

    let key = create!(ApiKey {
        name: "revoked",
        key_prefix: generated.prefix.clone(),
        last_four: generated.last_four.clone(),
        key_hash: generated.hash.clone(),
        scopes: "rates:read",
    })
    .await?;

    app.post(format!("/admin/api-keys/{}/revoke", key.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/api-keys");

    app.get("/api/v1/rates")
        .header("x-api-key", &generated.plaintext)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn the_api_updates_the_key_last_used_at(app: Application) -> laravel::Result<()> {
    let generated = api_key::generate();

    let key = create!(ApiKey {
        name: "tracked",
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: "rates:read",
    })
    .await?;

    assert!(key.last_used_at.is_none());

    app.get("/api/v1/status")
        .header("x-api-key", &generated.plaintext)
        .await
        .assert_ok();

    let key = ApiKey::find_or_fail(key.id).await?;
    assert!(key.last_used_at.is_some());

    Ok(())
}
