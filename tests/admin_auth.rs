use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) {
    app.get("/admin/api-keys")
        .await
        .assert_redirect_to("/admin/login");
}

#[laravel::test]
async fn an_admin_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Admin",
        email: "admin@example.com",
        password: "password",
    })
    .await?;

    let response = app
        .post("/admin/login")
        .form([("email", "admin@example.com"), ("password", "password")])
        .await;

    response
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_does_not_log_in(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Admin",
        email: "admin@example.com",
        password: "password",
    })
    .await?;

    app.post("/admin/login")
        .form([("email", "admin@example.com"), ("password", "incorrect")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_authenticated_admin_is_sent_to_the_dashboard_from_the_login_page(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Admin",
        email: "admin@example.com",
        password: "password",
    })
    .await?;

    app.get("/admin/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin");

    Ok(())
}

#[laravel::test]
async fn a_guest_sees_the_login_page(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_see("Inicia sesión")
        .assert_see("/images/logo-green.png")
        .assert_see("/favicon.png");
}

#[laravel::test]
async fn the_public_home_shows_the_monaca_logo(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("/images/logo-green.png")
        .assert_see("/favicon.png");
}

#[laravel::test]
async fn a_guest_is_redirected_to_the_login_page_from_the_dashboard(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
}

#[laravel::test]
async fn the_dashboard_shows_the_user_menu(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Admin BCV",
        email: "admin@example.com",
        password: "password",
    })
    .await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Abrir menú de usuario")
        .assert_see("Mi perfil")
        .assert_see("Cerrar sesión")
        .assert_see("/images/logo-green.png")
        .assert_see("/favicon.png");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_log_out(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Admin",
        email: "admin@example.com",
        password: "password",
    })
    .await?;

    app.post("/admin/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/login")
        .assert_guest();

    Ok(())
}
