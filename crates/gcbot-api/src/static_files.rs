use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use axum::Router as AxumRouter;
use rust_embed::RustEmbed;
use tower_http::compression::CompressionLayer;

#[derive(RustEmbed)]
#[folder = "../../frontend/dist"]
struct FrontendAssets;

pub async fn spa_handler(req: Request) -> Response {
    let path = req.uri().path().trim_start_matches('/');
    let requested = if path.is_empty() { "index.html" } else { path };

    if let Some(asset) = FrontendAssets::get(requested) {
        let mime = mime_guess::from_path(requested).first_or_octet_stream();
        let cache = if requested.starts_with("assets/")
            || requested.contains('.') && requested != "index.html"
        {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        return Response::builder()
            .status(200)
            .header("content-type", mime.as_ref())
            .header("cache-control", cache)
            .body(axum::body::Body::from(asset.data.into_owned()))
            .unwrap_or_else(|_| Response::new(axum::body::Body::empty()));
    }

    // API/WebSocket 不落到 SPA fallback
    if path.starts_with("api/") || path == "ws" || path == "healthz" {
        let mut res = Response::new(axum::body::Body::from("Not Found"));
        *res.status_mut() = axum::http::StatusCode::NOT_FOUND;
        return res;
    }

    // SPA fallback 到 index.html
    match FrontendAssets::get("index.html") {
        Some(index) => Response::builder()
            .status(200)
            .header("content-type", "text/html; charset=utf-8")
            .header("cache-control", "no-cache")
            .body(axum::body::Body::from(index.data.into_owned()))
            .unwrap_or_else(|_| Response::new(axum::body::Body::empty())),
        None => (
            axum::http::StatusCode::NOT_FOUND,
            "Frontend not built: frontend/dist/index.html missing",
        )
            .into_response(),
    }
}

pub fn apply_compression(router: AxumRouter) -> AxumRouter {
    router.layer(CompressionLayer::new())
}
