use laravel::prelude::*;

use crate::http::handlers::social;
use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // Demo: anyone can try the social login; no Laravel authentication.
    route.get("/auth/{provider}/redirect", social::redirect);
    route.get("/auth/{provider}/callback", social::callback);

    route.fallback(async || laravel::abort(404));
}
