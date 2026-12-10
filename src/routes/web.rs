use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{admin, public};
use crate::http::middleware::{EnsureUserIsActive, TrackActivityCauser};

pub fn routes(route: &mut Router) {
    route.get("/", public::home::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/admin/login", admin::auth::show_login);
        route.post("/admin/login", admin::auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route
            .middleware((EnsureUserIsActive, TrackActivityCauser))
            .group(|route| {
                route.get("/admin", admin::dashboard::index);
                route.post("/admin/logout", admin::auth::logout);

                route.get("/admin/api-keys", admin::api_keys::index);
                route.get("/admin/api-keys/create", admin::api_keys::create);
                route.post("/admin/api-keys", admin::api_keys::store);
                route.get("/admin/api-keys/{api_key}", admin::api_keys::show);
                route.post("/admin/api-keys/{api_key}/revoke", admin::api_keys::revoke);
                route.post("/admin/api-keys/{api_key}/rotate", admin::api_keys::rotate);
                route.post("/admin/api-keys/{api_key}/delete", admin::api_keys::destroy);

                route.get("/admin/status", admin::status::index);
                route.post("/admin/status/refresh", admin::status::refresh);

                route.get("/admin/activity", admin::activity::index);

                route.get("/admin/users", admin::users::index);
                route.get("/admin/users/create", admin::users::create);
                route.post("/admin/users", admin::users::store);
                route.get("/admin/users/{user}/edit", admin::users::edit);
                route.post("/admin/users/{user}", admin::users::update);
                route.post("/admin/users/{user}/toggle", admin::users::toggle);
                route.post("/admin/users/{user}/delete", admin::users::destroy);

                route.get("/admin/profile", admin::profile::edit);
                route.post("/admin/profile", admin::profile::update);
                route.post("/admin/profile/password", admin::profile::update_password);
            });
    });

    route.fallback(async || laravel::abort(404));
}
