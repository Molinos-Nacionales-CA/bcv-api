use laravel::auth::Authenticated;
use laravel::http::{Next, Request, Response, middleware};

use crate::activity;
use crate::models::User;

/// Guarda en el contexto de la petición quién está haciendo los cambios.
#[middleware]
pub async fn track_activity_causer(
    user: Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    activity::set_causer(user.id, &user.name);

    Ok(next.run(request).await)
}
