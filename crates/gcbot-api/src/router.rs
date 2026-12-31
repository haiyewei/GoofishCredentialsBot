use axum::middleware;
use axum::routing::{get, patch, post};
use axum::Router;

use crate::handlers;
use crate::middleware::{audit_middleware, csrf_middleware, security_headers_middleware};
use crate::state::AppState;
use crate::static_files::{apply_compression, spa_handler};

pub fn build_router(state: AppState) -> Router {
    let api_state = state.clone();
    let api = Router::new()
        // auth
        .route("/auth/status", get(handlers::auth::status))
        .route("/auth/setup", post(handlers::auth::setup))
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/logout", post(handlers::auth::logout))
        .route("/auth/me", get(handlers::auth::me))
        // system
        .route(
            "/system/settings",
            get(handlers::system::get_settings).patch(handlers::system::patch_settings),
        )
        .route("/system/dashboard", get(handlers::system::dashboard))
        .route("/system/ai/test", post(handlers::system::test_ai))
        // accounts
        .route(
            "/accounts",
            get(handlers::accounts::list).post(handlers::accounts::create),
        )
        .route(
            "/accounts/{id}",
            get(handlers::accounts::get)
                .patch(handlers::accounts::update)
                .delete(handlers::accounts::delete),
        )
        .route("/accounts/qr/start", post(handlers::accounts::qr_start))
        .route(
            "/accounts/qr/{session_id}/poll",
            get(handlers::accounts::qr_poll),
        )
        .route("/accounts/{id}/connect", post(handlers::accounts::connect))
        .route(
            "/accounts/{id}/disconnect",
            post(handlers::accounts::disconnect),
        )
        .route("/accounts/{id}/restart", post(handlers::accounts::restart))
        .route(
            "/accounts/{id}/profile",
            post(handlers::accounts::refresh_profile),
        )
        .route("/accounts/{id}/goods", get(handlers::accounts::goods))
        // orders
        .route("/orders", get(handlers::orders::list))
        .route("/orders/{order_id}", get(handlers::orders::get))
        .route(
            "/orders/{order_id}/refresh",
            post(handlers::orders::refresh),
        )
        .route("/orders/{order_id}/ship", post(handlers::orders::ship))
        // conversations
        .route(
            "/conversations",
            get(handlers::conversations::list).post(handlers::conversations::create),
        )
        .route(
            "/conversations/{id}/messages",
            get(handlers::conversations::messages).post(handlers::conversations::send),
        )
        .route(
            "/conversations/{id}/read",
            post(handlers::conversations::read),
        )
        .route(
            "/conversations/{id}/profile",
            post(handlers::conversations::sync_profile),
        )
        .route(
            "/conversations/{id}/history",
            post(handlers::conversations::sync_history),
        )
        .route(
            "/conversations/{id}/images",
            post(handlers::conversations::send_image)
                .layer(axum::extract::DefaultBodyLimit::max(14 * 1024 * 1024)),
        )
        // autoreply rules
        .route(
            "/autoreply-rules",
            get(handlers::autoreply::list).post(handlers::autoreply::create),
        )
        .route(
            "/autoreply-rules/{id}",
            patch(handlers::autoreply::update).delete(handlers::autoreply::delete),
        )
        // autosell rules + stock + delivery logs
        .route(
            "/autosell-rules",
            get(handlers::autosell::list).post(handlers::autosell::create),
        )
        .route(
            "/autosell-rules/{id}",
            get(handlers::autosell::get)
                .patch(handlers::autosell::update)
                .delete(handlers::autosell::delete),
        )
        .route(
            "/autosell-rules/{id}/stock",
            get(handlers::autosell::stock_list)
                .post(handlers::autosell::stock_add)
                .delete(handlers::autosell::stock_clear),
        )
        .route(
            "/stock/{id}",
            axum::routing::delete(handlers::autosell::stock_delete),
        )
        .route("/delivery-logs", get(handlers::autosell::logs))
        // workflows
        .route(
            "/workflows",
            get(handlers::workflows::list).post(handlers::workflows::create),
        )
        .route(
            "/workflows/{id}",
            get(handlers::workflows::get)
                .patch(handlers::workflows::update)
                .delete(handlers::workflows::delete),
        )
        .route(
            "/workflows/{id}/default",
            post(handlers::workflows::set_default),
        )
        .route(
            "/workflows/{id}/validate",
            post(handlers::workflows::validate),
        )
        .route(
            "/workflows/{id}/executions",
            get(handlers::workflows::executions),
        )
        .route(
            "/workflow-executions",
            get(handlers::workflows::all_executions),
        )
        .route(
            "/workflow-executions/{id}",
            get(handlers::workflows::execution_detail),
        )
        // logs
        .route("/logs", get(handlers::logs::list))
        .layer(middleware::from_fn(csrf_middleware))
        .layer(middleware::from_fn_with_state(api_state, audit_middleware));

    let router = Router::new()
        .route("/healthz", get(handlers::healthz))
        .nest("/api/v1", api)
        .route("/ws", get(handlers::ws::ws_handler))
        .fallback(spa_handler)
        .with_state(state)
        .layer(middleware::from_fn(security_headers_middleware));

    apply_compression(router)
}
