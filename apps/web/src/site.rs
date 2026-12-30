//! The pages of the site, as Vite builds them, and how long a browser keeps each
//! file.

use std::path::Path;

use axum::{
    Router,
    http::{HeaderValue, StatusCode, header},
    middleware,
    response::Response,
};
use tower_http::services::{ServeDir, ServeFile};

/// The addresses of the site in `folder`. Without a built site there are none.
pub(crate) fn router(folder: &Path) -> Router {
    let index = folder.join("index.html");
    if !index.is_file() {
        tracing::warn!(
            "in {} non c'è il sito: rispondono solo le API",
            folder.display()
        );
        return Router::new();
    }
    // Vite names these after their content: a new version has a new address.
    let hashed = Router::new()
        .nest_service("/app", ServeDir::new(folder.join("app")))
        .route_layer(middleware::map_response(forever));
    // The art keeps its names when it changes.
    let art = Router::new()
        .nest_service("/assets", ServeDir::new(folder.join("assets")))
        .route_layer(middleware::map_response(for_an_hour));
    // Any other address that is not a file is a page: the site reads it.
    let pages = Router::new()
        .fallback_service(ServeDir::new(folder).fallback(ServeFile::new(index)))
        .layer(middleware::map_response(ask_again));
    hashed.merge(art).merge(pages)
}

async fn forever(response: Response) -> Response {
    cached(response, "public, max-age=31536000, immutable")
}

async fn for_an_hour(response: Response) -> Response {
    cached(response, "public, max-age=3600")
}

async fn ask_again(response: Response) -> Response {
    cached(response, "no-cache")
}

/// A missing file must not be remembered as missing.
fn cached(mut response: Response, how: &'static str) -> Response {
    if response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED {
        let headers = response.headers_mut();
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(how));
    }
    response
}
