use axum::extract::Request;
use axum::{
    Router,
    extract::State,
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::IntoResponse,
    routing::get,
};
use axum_login::AuthManagerLayer;
use tower_http::{
    limit::RequestBodyLimitLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tower_sessions_sqlx_store::MySqlStore;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    modules::auth::{backend::AuthBackend, create_router},
    state::AppState,
    util::http::middleware,
    ws::ws_handler,
};

pub type AppAuthLayer = AuthManagerLayer<AuthBackend, MySqlStore>;

/// Build the HTTP router. Kept separate from startup so tests can reuse it.
pub fn router(state: AppState, auth_layer: AppAuthLayer) -> Router {
    let cors = middleware::cors::boot(&state.config.cors_origin);
    let body_limit = RequestBodyLimitLayer::new(state.config.request_body_limit);
    let timeout = TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        std::time::Duration::from_secs(state.config.request_timeout_secs),
    );

    let absolute_secs = state.config.session_absolute_secs;

    let absolute_expiry = axum::middleware::from_fn(
        move |session: tower_sessions::Session, request: Request, next: Next| {
            absolute_session_expiry(absolute_secs, session, request, next)
        },
    );

    Router::<AppState>::new()
        .route("/health", get(|| async { "OK" }))
        .route("/health/ready", get(ready))
        .route("/ws", get(ws_handler))
        .nest("/api/v1/auth", create_router())
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", crate::openapi::ApiDoc::openapi()),
        )
        .layer(absolute_expiry)
        .layer(auth_layer)
        .layer(cors)
        .layer(body_limit)
        .layer(timeout)
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .with_state(state)
}

use axum::response::Response;

async fn absolute_session_expiry(
    absolute_secs: u64,
    session: tower_sessions::Session,
    request: Request,
    next: Next,
) -> Response {
    if let Ok(Some(created)) = session.get::<time::OffsetDateTime>("created_at").await {
        let age = time::OffsetDateTime::now_utc() - created;
        if age > time::Duration::seconds(absolute_secs as i64) {
            session.flush().await.ok();
            if request.uri().path().starts_with("/api/") {
                return (
                    axum::http::StatusCode::UNAUTHORIZED,
                    axum::Json(serde_json::json!({
                        "success": false,
                        "message": "Session expired",
                        "data": null,
                        "errors": null
                    })),
                )
                    .into_response();
            }
            return axum::response::Redirect::to("/auth/login").into_response();
        }
    }
    next.run(request).await
}
async fn ready(State(state): State<AppState>) -> impl IntoResponse {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => (StatusCode::OK, "OK").into_response(),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "not ready").into_response(),
    }
}
