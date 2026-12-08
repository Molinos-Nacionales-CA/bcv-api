use laravel::prelude::*;

use crate::http::handlers::rates;
use crate::http::middleware::RequireApiKey;

pub fn routes(route: &mut Router) {
    route.middleware(RequireApiKey).group(|route| {
        route.get("/v1/rates", rates::index);
        route.get("/v1/rates/{currency}", rates::show);
        route.get("/v1/rates/{currency}/history", rates::history);
        route.post("/v1/rates/refresh", rates::refresh);
        route.get("/v1/status", rates::status);
    });

    route.fallback(async || laravel::abort(404));
}
