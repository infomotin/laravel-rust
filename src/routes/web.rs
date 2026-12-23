use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::http::handlers::auth;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/login", auth::login);
    route.get("/admin/register", auth::admin_form);

    route.fallback(async || laravel::abort(404));
}
