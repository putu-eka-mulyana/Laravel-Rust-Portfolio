use laravel::http::middleware::CacheHeaders;
use laravel::prelude::*;

use crate::http::handlers::images;

pub fn routes(route: &mut Router) {
    route
        .get("/uploads/{filename}", images::serve)
        .middleware(CacheHeaders::new().public().max_age(7.days()).immutable());
}
