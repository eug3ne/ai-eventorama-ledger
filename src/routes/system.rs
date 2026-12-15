use laravel::prelude::*;

use crate::http::handlers::system;

pub fn routes(route: &mut Router) {
    route.get("/ready", system::readiness);
}
