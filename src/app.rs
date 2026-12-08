use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_commands(|commands, _| {
            commands.add::<crate::console::commands::FetchRates>();
            commands.add::<crate::console::commands::CreateAdmin>();
            commands.add::<crate::console::commands::CreateApiKey>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.trust_proxies(["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16"]);
        })
}

pub fn create() -> Application {
    configure().create()
}
