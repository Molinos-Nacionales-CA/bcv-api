use app::models::User;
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
async fn an_admin_can_list_users(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    create!(User {
        name: "Operador",
        email: "operador@example.com",
        password: "password",
    })
    .await?;

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Operador")
        .assert_see("operador@example.com");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_search_users(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    create!(User {
        name: "Buscado",
        email: "buscado@example.com",
        password: "password",
    })
    .await?;

    app.get("/admin/users?q=buscado")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("buscado@example.com");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_create_a_user(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    app.post("/admin/users")
        .acting_as(&admin)
        .form([
            ("name", "Nuevo Usuario"),
            ("email", "nuevo@example.com"),
            ("active", "1"),
            ("password", "Password123!"),
            ("password_confirmation", "Password123!"),
        ])
        .await
        .assert_redirect_to("/admin/users");

    let user = User::first_where(User::email.eq("nuevo@example.com")).await?;
    let user = user.expect("the user should be stored");

    assert!(user.active);
    assert_ne!(user.password.as_str(), "Password123!");
    assert!(user.password.as_str().starts_with("$2y$"));

    Ok(())
}

#[laravel::test]
async fn a_duplicate_email_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    app.post("/admin/users")
        .acting_as(&admin)
        .from("/admin/users/create")
        .form([
            ("name", "Duplicado"),
            ("email", "admin@example.com"),
            ("active", "1"),
            ("password", "Password123!"),
            ("password_confirmation", "Password123!"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn an_admin_can_update_a_user_without_changing_the_password(
    app: Application,
) -> laravel::Result<()> {
    let admin = admin().await;

    let target = create!(User {
        name: "Viejo",
        email: "viejo@example.com",
        password: "password",
    })
    .await?;

    let old_hash = target.password.as_str().to_owned();

    app.post(format!("/admin/users/{}", target.id))
        .acting_as(&admin)
        .form([
            ("name", "Actualizado"),
            ("email", "actualizado@example.com"),
            ("active", "0"),
        ])
        .await
        .assert_redirect_to("/admin/users");

    let target = User::find_or_fail(target.id).await?;

    assert_eq!(target.name, "Actualizado");
    assert_eq!(target.email, "actualizado@example.com");
    assert!(!target.active);
    assert_eq!(target.password.as_str(), old_hash);

    Ok(())
}

#[laravel::test]
async fn an_admin_can_change_another_users_password(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    let target = create!(User {
        name: "Viejo",
        email: "viejo@example.com",
        password: "password",
    })
    .await?;

    app.post(format!("/admin/users/{}", target.id))
        .acting_as(&admin)
        .form([
            ("name", "Viejo"),
            ("email", "viejo@example.com"),
            ("active", "1"),
            ("password", "NewPassword123!"),
            ("password_confirmation", "NewPassword123!"),
        ])
        .await
        .assert_redirect_to("/admin/users");

    let target = User::find_or_fail(target.id).await?;

    assert!(laravel::hash::check("NewPassword123!", target.password.as_str()).await);

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_deactivate_their_own_account(app: Application) -> laravel::Result<()> {
    let admin = admin().await;
    let edit_url = format!("/admin/users/{}/edit", admin.id);

    app.post(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .from(&edit_url)
        .form([
            ("name", "Admin"),
            ("email", "admin@example.com"),
            ("active", "0"),
        ])
        .await
        .assert_redirect_back_with_errors(&["active"]);

    let admin = User::find_or_fail(admin.id).await?;
    assert!(admin.active);

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_delete_their_own_account(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    app.post(format!("/admin/users/{}/delete", admin.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/users");

    app.assert_database_has("users", json!({ "id": admin.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_admin_can_toggle_and_delete_another_user(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    let target = create!(User {
        name: "Temporal",
        email: "temporal@example.com",
        password: "password",
    })
    .await?;

    app.post(format!("/admin/users/{}/toggle", target.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/users");

    let target = User::find_or_fail(target.id).await?;
    assert!(!target.active);

    app.post(format!("/admin/users/{}/delete", target.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/users");

    app.assert_database_missing("users", json!({ "id": target.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_inactive_user_cannot_log_in(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Inactivo",
        email: "inactivo@example.com",
        password: "password",
        active: false,
    })
    .await?;

    app.post("/admin/login")
        .form([("email", "inactivo@example.com"), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_deactivated_user_is_logged_out_on_the_next_request(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Sesion",
        email: "sesion@example.com",
        password: "password",
    })
    .await?;

    app.get("/admin").acting_as(&user).await.assert_ok();

    let mut user = User::find_or_fail(user.id).await?;
    user.update().active(false).await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/login");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    app.post("/admin/profile")
        .acting_as(&admin)
        .form([
            ("name", "Admin Actualizado"),
            ("email", "admin2@example.com"),
        ])
        .await
        .assert_redirect_to("/admin/profile");

    let admin = User::find_or_fail(admin.id).await?;

    assert_eq!(admin.name, "Admin Actualizado");
    assert_eq!(admin.email, "admin2@example.com");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_change_their_own_password(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    app.post("/admin/profile/password")
        .acting_as(&admin)
        .form([
            ("current_password", "password"),
            ("password", "NewPassword123!"),
            ("password_confirmation", "NewPassword123!"),
        ])
        .await
        .assert_redirect_to("/admin/profile");

    let admin = User::find_or_fail(admin.id).await?;

    assert!(laravel::hash::check("NewPassword123!", admin.password.as_str()).await);

    Ok(())
}

#[laravel::test]
async fn a_wrong_current_password_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = admin().await;

    app.post("/admin/profile/password")
        .acting_as(&admin)
        .from("/admin/profile")
        .form([
            ("current_password", "incorrect"),
            ("password", "NewPassword123!"),
            ("password_confirmation", "NewPassword123!"),
        ])
        .await
        .assert_redirect_to("/admin/profile")
        .assert_invalid_in("password", &["current_password"]);

    Ok(())
}
