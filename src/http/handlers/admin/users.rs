use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};
use laravel::view::{View, data, view};

use crate::models::User;

use super::{UserFormView, UserRow};

#[laravel::query]
pub struct UserFilters {
    #[default]
    pub q: String,
    #[default = 1]
    pub page: u64,
}

pub async fn index(
    current: Authenticated<User>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<View> {
    let q = filters.q.trim().to_owned();
    let mut query = User::query();

    if !q.is_empty() {
        query = query.filter(User::name.contains(q.as_str()) | User::email.contains(q.as_str()));
    }

    let total = query.count().await?;
    let per_page = 20u64;
    let last_page = total.div_ceil(per_page).max(1);
    let page = filters.page.max(1).min(last_page);

    let users = query
        .order_by(User::name)
        .limit(per_page)
        .offset((page - 1) * per_page)
        .get()
        .await?;

    let active_count = active_users().await?;
    let users: Vec<UserRow> = users
        .iter()
        .map(|user| UserRow::from_user(user, current.id, active_count))
        .collect();

    Ok(view(
        "admin.users.index",
        data! {
            admin_name => current.name.clone(),
            active => "users",
            users,
            q,
            page,
            last_page,
            total,
        },
    ))
}

pub async fn create(current: Authenticated<User>) -> laravel::Result<View> {
    Ok(view(
        "admin.users.create",
        data! {
            admin_name => current.name.clone(),
            active => "users",
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateUserForm {
    #[validate(required, max_length(255))]
    pub name: String,

    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,

    #[validate(required, password, confirmed)]
    pub password: Password,

    #[serde(default)]
    pub active: bool,
}

pub async fn store(Valid(form): Valid<CreateUserForm>) -> laravel::Result<Redirect> {
    create!(User {
        name: form.name,
        email: form.email,
        email_verified_at: laravel::now(),
        password: form.password,
        active: form.active,
    })
    .await?;

    Ok(Redirect::to("/admin/users").with("status", "Usuario creado correctamente."))
}

pub async fn edit(Params(id): Params<i64>, current: Authenticated<User>) -> laravel::Result<View> {
    let target = User::find_or_fail(id).await?;

    Ok(view(
        "admin.users.edit",
        data! {
            admin_name => current.name.clone(),
            active => "users",
            target => UserFormView::from(&target),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserForm {
    #[validate(required, max_length(255))]
    pub name: String,

    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,

    #[validate(password)]
    pub password: Option<Password>,

    #[serde(default)]
    pub password_confirmation: Option<String>,

    #[serde(default)]
    pub active: bool,
}

pub async fn update(
    Params(id): Params<i64>,
    current: Authenticated<User>,
    Valid(form): Valid<UpdateUserForm>,
) -> laravel::Result<Redirect> {
    let mut target = User::find_or_fail(id).await?;
    let active_count = active_users().await?;

    if target.id == current.id && !form.active {
        invalid!(active => "No puedes deshabilitar tu propia cuenta.");
    }

    if target.active && !form.active && active_count <= 1 {
        invalid!(active => "Debe quedar al menos un usuario activo.");
    }

    if let Some(existing) = User::first_where(User::email.eq(&form.email)).await?
        && existing.id != target.id
    {
        invalid!(email => "Ese correo ya está registrado.");
    }

    if let Some(password) = &form.password
        && form.password_confirmation.as_deref() != Some(password.as_str())
    {
        invalid!(password => "La confirmación de la contraseña no coincide.");
    }

    let mut update = target
        .update()
        .name(form.name)
        .email(form.email)
        .active(form.active);

    if let Some(password) = form.password {
        update = update.password(password);
    }

    update.await?;

    Ok(Redirect::to("/admin/users").with("status", "Usuario actualizado correctamente."))
}

pub async fn toggle(
    Params(id): Params<i64>,
    current: Authenticated<User>,
) -> laravel::Result<Redirect> {
    let mut target = User::find_or_fail(id).await?;

    if target.id == current.id {
        return Ok(
            Redirect::to("/admin/users").with("status", "No puedes desactivar tu propia cuenta.")
        );
    }

    if target.active && active_users().await? <= 1 {
        return Ok(
            Redirect::to("/admin/users").with("status", "Debe quedar al menos un usuario activo.")
        );
    }

    let active = !target.active;
    target.update().active(active).await?;

    Ok(Redirect::to("/admin/users").with(
        "status",
        if active {
            "Usuario activado."
        } else {
            "Usuario desactivado."
        },
    ))
}

pub async fn destroy(
    Params(id): Params<i64>,
    current: Authenticated<User>,
) -> laravel::Result<Redirect> {
    let target = User::find_or_fail(id).await?;

    if target.id == current.id {
        return Ok(
            Redirect::to("/admin/users").with("status", "No puedes eliminar tu propia cuenta.")
        );
    }

    if target.active && active_users().await? <= 1 {
        return Ok(
            Redirect::to("/admin/users").with("status", "Debe quedar al menos un usuario activo.")
        );
    }

    target.delete().await?;

    Ok(Redirect::to("/admin/users").with("status", "Usuario eliminado."))
}

async fn active_users() -> laravel::Result<u64> {
    User::query().filter(User::active.eq(true)).count().await
}
