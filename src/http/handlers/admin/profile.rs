use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};
use laravel::view::{View, data, view};

use crate::models::User;

use super::UserFormView;

pub async fn edit(user: Authenticated<User>) -> laravel::Result<View> {
    Ok(view(
        "admin.profile",
        data! {
            admin_name => user.name.clone(),
            active => "profile",
            profile => UserFormView::from(&*user),
        },
    ))
}

#[laravel::input]
#[validate(authenticated, form = "profile")]
pub struct UpdateProfileForm {
    #[validate(required, max_length(255))]
    pub name: String,

    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

pub async fn update(
    user: Authenticated<User>,
    Valid(form): Valid<UpdateProfileForm>,
) -> laravel::Result<Redirect> {
    if let Some(existing) = User::first_where(User::email.eq(&form.email)).await?
        && existing.id != user.id
    {
        invalid!(email => "Ese correo ya está registrado.");
    }

    let mut user = user.0;
    user.update().name(form.name).email(form.email).await?;

    Ok(Redirect::to("/admin/profile").with("status", "Perfil actualizado correctamente."))
}

#[laravel::input]
#[validate(authenticated, form = "password")]
pub struct UpdatePasswordForm {
    #[validate(required, current_password)]
    pub current_password: Password,

    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn update_password(
    auth: Auth<User>,
    Valid(form): Valid<UpdatePasswordForm>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::to("/admin/profile").with(
        "status",
        "Contraseña actualizada. Se cerraron las sesiones en otros dispositivos.",
    ))
}
