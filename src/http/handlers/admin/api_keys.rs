use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::{Valid, invalid};
use laravel::view::{View, data, view};

use crate::auth::api_key;
use crate::models::{ApiKey, User};

use super::{ApiKeyDetail, ApiKeyRow};

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let keys = ApiKey::query()
        .order_by(ApiKey::created_at.desc())
        .get()
        .await?;

    let keys: Vec<ApiKeyRow> = keys.iter().map(ApiKeyRow::from).collect();

    Ok(view(
        "admin.api_keys.index",
        data! {
            admin_name => user.name.clone(),
            active => "api_keys",
            keys,
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<View> {
    Ok(view(
        "admin.api_keys.create",
        data! {
            admin_name => user.name.clone(),
            active => "api_keys",
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateApiKeyForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[serde(default)]
    pub scope_read: bool,
    #[serde(default)]
    pub scope_refresh: bool,
    #[serde(default)]
    pub expiration: String,
}

pub async fn store(
    user: Authenticated<User>,
    Valid(form): Valid<CreateApiKeyForm>,
) -> laravel::Result<Redirect> {
    let mut scopes = Vec::new();

    if form.scope_read {
        scopes.push(api_key::SCOPE_READ);
    }

    if form.scope_refresh {
        scopes.push(api_key::SCOPE_REFRESH);
    }

    if scopes.is_empty() {
        invalid!(scope_read => "Selecciona al menos un permiso.");
    }

    let expires_at = match form.expiration.as_str() {
        "30" => Some(laravel::now() + 30.days()),
        "90" => Some(laravel::now() + 90.days()),
        "365" => Some(laravel::now() + 365.days()),
        _ => None,
    };

    let generated = api_key::generate();

    let key = create!(ApiKey {
        name: form.name,
        key_prefix: generated.prefix,
        last_four: generated.last_four,
        key_hash: generated.hash,
        scopes: scopes.join(","),
        expires_at,
        created_by: Some(user.id),
    })
    .await?;

    Ok(Redirect::to(format!("/admin/api-keys/{}", key.id))
        .with("status", "API key creada correctamente.")
        .with("new_api_key", generated.plaintext))
}

pub async fn show(Params(id): Params<i64>, user: Authenticated<User>) -> laravel::Result<View> {
    let key = ApiKey::find_or_fail(id).await?;

    Ok(view(
        "admin.api_keys.show",
        data! {
            admin_name => user.name.clone(),
            active => "api_keys",
            key => ApiKeyDetail::from(&key),
        },
    )
    .with_header("cache-control", "no-store"))
}

pub async fn revoke(
    Params(id): Params<i64>,
    user: Authenticated<User>,
) -> laravel::Result<Redirect> {
    let mut key = ApiKey::find_or_fail(id).await?;

    if key.revoked_at.is_none() {
        key.update()
            .revoked_at(laravel::now())
            .revoked_by(Some(user.id))
            .await?;
    }

    Ok(Redirect::to("/admin/api-keys").with("status", "API key revocada."))
}

pub async fn destroy(
    Params(id): Params<i64>,
    _user: Authenticated<User>,
) -> laravel::Result<Redirect> {
    let key = ApiKey::find_or_fail(id).await?;

    if key.revoked_at.is_none() {
        return Ok(Redirect::to("/admin/api-keys")
            .with("status", "Primero revoca la API key antes de eliminarla."));
    }

    key.delete().await?;

    Ok(Redirect::to("/admin/api-keys").with("status", "API key eliminada."))
}
