use app::auth::api_key;
use app::models::{ApiKey, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use std::sync::{Arc, Mutex};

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
async fn the_key_detail_page_offers_the_new_key_for_copying(
    app: Application,
) -> laravel::Result<()> {
    let user = admin().await;
    let generated = api_key::generate();

    let key = create!(ApiKey {
        name: "recien-creada",
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: "rates:read",
    })
    .await?;

    app.get(format!("/admin/api-keys/{}", key.id))
        .acting_as(&user)
        .with_session(json!({ "new_api_key": generated.plaintext.clone() }))
        .await
        .assert_ok()
        .assert_see(&generated.plaintext)
        .assert_see("Copiar")
        .assert_see_html("data-confirm-title=\"Rotar API key\"")
        .assert_dont_see("return confirm(");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_rotate_an_active_key(app: Application) -> laravel::Result<()> {
    let user = admin().await;
    let generated = api_key::generate();

    let key = create!(ApiKey {
        name: "rotativa",
        key_prefix: generated.prefix.clone(),
        last_four: generated.last_four.clone(),
        key_hash: generated.hash.clone(),
        scopes: "rates:read",
        expires_at: Some(laravel::now() + 30.days()),
    })
    .await?;

    let flashed = Arc::new(Mutex::new(None::<String>));
    let slot = flashed.clone();

    app.post(format!("/admin/api-keys/{}/rotate", key.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/admin/api-keys/{}", key.id))
        .assert_session_has(
            "status",
            "API key rotada. La key anterior dejó de funcionar.",
        )
        .assert_session_where("new_api_key", move |new_key: String| {
            let valid = new_key.starts_with("bcv_") && new_key.len() == 52;
            *slot.lock().expect("the slot should lock") = Some(new_key);

            valid
        });

    let rotated = ApiKey::find_or_fail(key.id).await?;

    assert_ne!(rotated.key_hash, generated.hash);
    assert_ne!(rotated.key_prefix, generated.prefix);
    assert_ne!(rotated.last_four, generated.last_four);
    assert_eq!(rotated.rotated_by, Some(user.id));
    assert!(rotated.rotated_at.is_some());
    assert!(rotated.is_active());
    assert!(
        rotated
            .expires_at
            .is_some_and(|expires_at| expires_at > laravel::now().into())
    );

    // La key anterior deja de funcionar y la nueva pasa a ser válida.
    app.get("/api/v1/status")
        .header("x-api-key", &generated.plaintext)
        .await
        .assert_unauthorized();

    let new_key = flashed
        .lock()
        .expect("the slot should lock")
        .clone()
        .expect("the rotation should flash the new key");

    app.get("/api/v1/status")
        .header("x-api-key", &new_key)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn rotating_a_revoked_key_reactivates_it(app: Application) -> laravel::Result<()> {
    let user = admin().await;
    let generated = api_key::generate();

    let key = create!(ApiKey {
        name: "revocada",
        key_prefix: generated.prefix.clone(),
        last_four: generated.last_four.clone(),
        key_hash: generated.hash.clone(),
        scopes: "rates:read",
        revoked_at: Some(laravel::now()),
        revoked_by: Some(user.id),
    })
    .await?;

    app.post(format!("/admin/api-keys/{}/rotate", key.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/admin/api-keys/{}", key.id))
        .assert_session_present("new_api_key");

    let rotated = ApiKey::find_or_fail(key.id).await?;

    assert!(rotated.revoked_at.is_none());
    assert!(rotated.revoked_by.is_none());
    assert!(rotated.is_active());
    assert!(rotated.expires_at.is_none());

    app.get("/api/v1/status")
        .header("x-api-key", &generated.plaintext)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn rotating_an_expired_key_renews_the_original_window(
    app: Application,
) -> laravel::Result<()> {
    let user = admin().await;
    let generated = api_key::generate();
    let created = laravel::now() - 40.days();
    let expired = laravel::now() - 10.days();

    let key = create!(ApiKey {
        name: "vencida",
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: "rates:read",
        expires_at: Some(expired.timestamp()),
        created_at: created.timestamp(),
        updated_at: created.timestamp(),
    })
    .await?;

    assert!(!key.is_active());

    app.post(format!("/admin/api-keys/{}/rotate", key.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/admin/api-keys/{}", key.id))
        .assert_session_present("new_api_key");

    let rotated = ApiKey::find_or_fail(key.id).await?;
    let renewed = rotated
        .expires_at
        .expect("una key expirada debe conservar su vencimiento");

    assert!(renewed > laravel::now().into());
    assert!(renewed > (laravel::now() + 29.days()).into());
    assert!(rotated.is_active());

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
