use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::{
    auth::guard::ApiTokens,
    http::handlers::{system, users},
};

pub fn routes(route: &mut Router) {
    route.get("/version", system::version);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", users::me);
        route.get("/users/{user}", users::show);
    });

    route.fallback(async || laravel::abort(404));
}
