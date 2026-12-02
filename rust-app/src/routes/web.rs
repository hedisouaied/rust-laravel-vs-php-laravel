use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{tasks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    resource!(tasks::{index, store, destroy});
    resource!(tasks::completion).single();

    route.fallback(async || laravel::abort(404));
}
