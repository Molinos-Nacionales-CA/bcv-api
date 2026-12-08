use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use laravel::view::{View, data, view};

use crate::models::User;

#[laravel::auth::page(login)]
pub async fn show_login() -> View {
    view("admin.auth.login", data! {}).with_header("cache-control", "no-store")
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

pub async fn login(auth: Auth<User>, login: ValidRequest<LoginForm>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!(
        "login:{}|{}",
        login.email.to_lowercase(),
        login.request().ip()
    );

    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "Estas credenciales no coinciden con nuestros registros.");
    };

    if !user.active {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "Tu cuenta está deshabilitada. Contacta al administrador.");
    }

    rate_limit::clear(&key).await?;
    auth.login(&user).remember(login.remember).await?;

    Ok(Redirect::intended(super::dashboard::index, ()))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/admin/login").with("status", "Sesión cerrada."))
}
