use laravel::http::{Next, middleware};
use laravel::prelude::*;

const ASSET_PREFIX: &str = "/build/assets/";

#[middleware]
pub async fn cache_build_assets(request: Request, next: Next) -> Response {
    let is_asset = request.path().starts_with(ASSET_PREFIX);
    let response = next.run(request).await;

    if is_asset && response.status().is_success() {
        return response
            .with_header("cache-control", "public, max-age=31536000, immutable")
            .with_header("vary", "accept-encoding");
    }

    response
}
