use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::bookmarks;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/bookmarks");

    resource!(bookmarks);

    route.fallback(async || laravel::abort(404));
}
