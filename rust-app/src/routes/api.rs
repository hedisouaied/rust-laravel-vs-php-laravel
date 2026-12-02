use laravel::prelude::*;
use laravel::routing::resource;
use serde_json::json;

use crate::http::handlers::api::tasks;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    resource!(tasks::{index, show});
}
