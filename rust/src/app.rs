use laravel::foundation::ApplicationBuilder;
use laravel::http::layer;
use laravel::{Application, inertia, model};
use tower_http::compression::CompressionLayer;

use crate::http::middleware::{HandleInertiaRequests, cache_build_assets, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, env| {
            config.set(crate::http::handlers::images::PortfolioImages {
                disk: env
                    .get("PORTFOLIO_FILESYSTEM_DISK")
                    .unwrap_or_else(|| "public".to_string()),
            });
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .routes(routes::files::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // nginx-proxy-manager terminates TLS on the docker network (172.18.0.0/16)
            // and forwards X-Forwarded-Proto/Host. Without trusting it the kernel strips
            // those headers and generated URLs fall back to `http://`.
            middleware.trust_proxies(["172.16.0.0/12"]);
            middleware.append(layer(CompressionLayer::new()));
            middleware.append(cache_build_assets);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
