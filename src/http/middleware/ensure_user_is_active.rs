use laravel::auth::{Auth, Authenticated};
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Cierra la sesión de un usuario que fue deshabilitado desde el panel.
#[middleware]
pub async fn ensure_user_is_active(
    user: Authenticated<User>,
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if user.active {
        return Ok(next.run(request).await);
    }

    auth.logout().await?;

    Ok(Redirect::to("/admin/login")
        .with(
            "status",
            "Tu cuenta fue deshabilitada. Contacta al administrador.",
        )
        .into_response())
}
