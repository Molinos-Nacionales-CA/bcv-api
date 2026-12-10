use app::auth::api_key;
use app::models::{ActivityLog, ApiKey, User};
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

async fn logs_of(kind: &str) -> Vec<ActivityLog> {
    ActivityLog::query()
        .filter(ActivityLog::subject_type.eq(kind))
        .order_by(ActivityLog::id)
        .get()
        .await
        .expect("the activity log should be readable")
}

#[laravel::test]
async fn creating_a_model_records_the_changes_without_secrets(
    app: Application,
) -> laravel::Result<()> {
    let _ = &app;

    create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "super-secreto",
    })
    .await?;

    let logs = logs_of("user").await;
    let log = logs.first().expect("the create should be logged");

    assert_eq!(log.event, "created");
    assert_eq!(log.subject_label.as_deref(), Some("ada@example.com"));
    assert!(log.causer_id.is_none());
    assert!(log.updated_at >= log.created_at);

    let changes = log
        .properties
        .get("changes")
        .and_then(|changes| changes.as_object())
        .expect("the log should describe the changes");

    assert!(changes.contains_key("email"));
    assert_eq!(changes["password"]["redacted"], serde_json::json!(true));
    assert!(!changes.contains_key("created_at"));
    assert!(!changes.contains_key("updated_at"));
    assert!(!log.properties.to_string().contains("super-secreto"));

    Ok(())
}

#[laravel::test]
async fn updating_a_model_records_only_the_changed_columns(
    app: Application,
) -> laravel::Result<()> {
    let _ = &app;

    let mut user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    user.update().name("Grace").await?;

    let logs = logs_of("user").await;
    let log = logs.last().expect("the update should be logged");

    assert_eq!(log.event, "updated");

    let changes = log
        .properties
        .get("changes")
        .and_then(|changes| changes.as_object())
        .expect("the log should describe the changes");

    assert_eq!(changes["name"]["old"], serde_json::json!("Ada"));
    assert_eq!(changes["name"]["new"], serde_json::json!("Grace"));
    assert!(!changes.contains_key("email"));
    assert!(!changes.contains_key("updated_at"));

    Ok(())
}

#[laravel::test]
async fn deleting_a_model_records_the_previous_values(app: Application) -> laravel::Result<()> {
    let _ = &app;

    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    user.delete().await?;

    let log = logs_of("user")
        .await
        .pop()
        .expect("the delete should be logged");

    assert_eq!(log.event, "deleted");

    let changes = log
        .properties
        .get("changes")
        .and_then(|changes| changes.as_object())
        .expect("the log should describe the changes");

    assert_eq!(
        changes["email"]["old"],
        serde_json::json!("ada@example.com")
    );
    assert!(changes["email"].get("new").is_none());

    Ok(())
}

#[laravel::test]
async fn the_api_key_usage_touch_is_not_logged(app: Application) -> laravel::Result<()> {
    let generated = api_key::generate();

    create!(ApiKey {
        name: "consumidora",
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: "rates:read",
    })
    .await?;

    let before = logs_of("api_key").await.len();

    app.get("/api/v1/status")
        .header("x-api-key", &generated.plaintext)
        .await
        .assert_ok();

    assert_eq!(logs_of("api_key").await.len(), before);

    Ok(())
}

#[laravel::test]
async fn the_admin_middleware_attributes_the_causer(app: Application) -> laravel::Result<()> {
    let user = admin().await;

    app.post("/admin/api-keys")
        .acting_as(&user)
        .form([
            ("name", "monaca-web"),
            ("scope_read", "1"),
            ("expiration", "never"),
        ])
        .await
        .assert_redirect_contains("/admin/api-keys/");

    let log = logs_of("api_key")
        .await
        .pop()
        .expect("the API key creation should be logged");

    assert_eq!(log.causer_id, Some(user.id));
    assert_eq!(log.causer_name.as_deref(), Some("Admin"));
    assert_eq!(log.subject_label.as_deref(), Some("monaca-web"));

    let changes = log.properties.get("changes").expect("changes");
    assert_eq!(changes["key_hash"]["redacted"], serde_json::json!(true));

    Ok(())
}

#[laravel::test]
async fn the_activity_page_lists_the_entries(app: Application) -> laravel::Result<()> {
    let user = admin().await;

    app.get("/admin/activity")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Actividad")
        .assert_see("Creado")
        .assert_see("admin@example.com");

    Ok(())
}
