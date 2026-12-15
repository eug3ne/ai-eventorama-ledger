use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .routes(routes::system::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, config| {
            let debug = config.app.debug;

            errors.dont_flash(["api_token", "authorization", "token"]);
            errors.respond(move |response, error, request| {
                if !request.wants_json() && !request.path().starts_with("/api/") {
                    return response.with_header("cache-control", "no-store");
                }

                crate::foundation::api::error_response(response, error, request, debug)
                    .with_header("cache-control", "no-store")
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
