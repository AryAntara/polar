//! Integration tests for the session-auth HTTP contract.
//!
//! Run with a disposable MySQL/MariaDB server:
//!
//! ```sh
//! DATABASE_URL='mysql://root@127.0.0.1:3307/a_basic_rust' cargo test
//! ```
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::MySqlPool;
use std::net::SocketAddr;
use std::time::Duration;
use tower::ServiceExt;

use axum::extract::ConnectInfo;
use polar::{app, bootstrap, config::env::Config, queues};

async fn test_app(pool: MySqlPool) -> Router {
    let config = Config {
        db_url: String::new(),
        host: "127.0.0.1".to_string(),
        port: 0,
        session_ttl_secs: 60 * 60,
        session_absolute_secs: 60 * 60 * 24 * 30,
        session_secure: false,
        cors_origin: "http://localhost:5173".to_string(),
        request_body_limit: 1_048_576,
        request_timeout_secs: 30,
    };
    let parts = bootstrap::build_http(pool, config)
        .await
        .expect("failed to build app");
    app::router(parts.state, parts.auth_layer)
}

fn register_body(username: &str) -> Value {
    json!({
        "name": "Test User",
        "email": format!("{username}@example.com"),
        "password": "password123",
        "confirm_password": "password123",
    })
}

fn request(method: Method, uri: &str, body: Option<Value>, cookie: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");

    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }

    let body = match body {
        Some(value) => Body::from(value.to_string()),
        None => Body::empty(),
    };

    let mut request = builder.body(body).expect("failed to build request");
    request
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 1234))));
    request
}

struct Reply {
    status: StatusCode,
    body: Value,
    set_cookie: Option<String>,
}

async fn send(app: &Router, request: Request<Body>) -> Reply {
    let response = app.clone().oneshot(request).await.expect("request failed");

    let status = response.status();
    let set_cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("failed to read body")
        .to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);

    Reply {
        status,
        body,
        set_cookie,
    }
}

/// Turn `session=...; HttpOnly; ...` into the value for a `Cookie` header.
fn cookie_value(set_cookie: &str) -> String {
    set_cookie
        .split(';')
        .next()
        .expect("empty Set-Cookie")
        .to_string()
}

async fn register(app: &Router, username: &str) -> Reply {
    send(
        app,
        request(
            Method::POST,
            "/api/v1/auth/register",
            Some(register_body(username)),
            None,
        ),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn register_creates_session_and_queues_welcome_email(pool: MySqlPool) {
    let app = test_app(pool.clone()).await;

    let reply = register(&app, "alice").await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.body["success"], true);
    assert_eq!(reply.body["data"]["email"], "alice@example.com");
    assert!(
        reply.body["data"].get("password_hash").is_none(),
        "response must not leak password_hash"
    );

    let set_cookie = reply
        .set_cookie
        .expect("register must set a session cookie");
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Lax"));

    let cookie = cookie_value(&set_cookie);
    let me = send(
        &app,
        request(Method::GET, "/api/v1/auth/me", None, Some(&cookie)),
    )
    .await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["data"]["email"], "alice@example.com");

    let queued: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jobs WHERE status = 'Pending'")
        .fetch_one(&pool)
        .await
        .expect("failed to count jobs");
    assert_eq!(queued, 1, "register must enqueue exactly one welcome email");
}

#[sqlx::test(migrations = "./migrations")]
async fn me_requires_a_session(pool: MySqlPool) {
    let app = test_app(pool).await;

    let reply = send(&app, request(Method::GET, "/api/v1/auth/me", None, None)).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.body["success"], false);
}

#[sqlx::test(migrations = "./migrations")]
async fn login_rejects_a_wrong_password(pool: MySqlPool) {
    let app = test_app(pool).await;
    register(&app, "bob").await;

    let reply = send(
        &app,
        request(
            Method::POST,
            "/api/v1/auth/login",
            Some(json!({ "email": "bob@example.com", "password": "wrong-password" })),
            None,
        ),
    )
    .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.body["message"], "Invalid username or password");
    assert!(reply.set_cookie.is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn login_creates_a_usable_session(pool: MySqlPool) {
    let app = test_app(pool).await;
    register(&app, "carol").await;

    let reply = send(
        &app,
        request(
            Method::POST,
            "/api/v1/auth/login",
            Some(json!({ "email": "carol@example.com", "password": "password123" })),
            None,
        ),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);

    let set_cookie = reply.set_cookie.expect("login must set a session cookie");
    let cookie = cookie_value(&set_cookie);
    let me = send(
        &app,
        request(Method::GET, "/api/v1/auth/me", None, Some(&cookie)),
    )
    .await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["data"]["email"], "carol@example.com");
}

#[sqlx::test(migrations = "./migrations")]
async fn logout_destroys_the_session(pool: MySqlPool) {
    let app = test_app(pool).await;

    let reply = register(&app, "dave").await;
    let cookie = cookie_value(
        reply
            .set_cookie
            .as_deref()
            .expect("register must set a session cookie"),
    );

    let logout = send(
        &app,
        request(Method::POST, "/api/v1/auth/logout", None, Some(&cookie)),
    )
    .await;
    assert_eq!(logout.status, StatusCode::OK);

    let me = send(
        &app,
        request(Method::GET, "/api/v1/auth/me", None, Some(&cookie)),
    )
    .await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn register_returns_field_level_validation_errors(pool: MySqlPool) {
    let app = test_app(pool).await;

    let reply = send(
        &app,
        request(
            Method::POST,
            "/api/v1/auth/register",
            Some(json!({
                "name": "Erin",
                "email": "not-an-email",
                "password": "short",
                "confirm_password": "short",
            })),
            None,
        ),
    )
    .await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.body["success"], false);
    assert!(reply.body["errors"]["email"].is_string());
    assert!(reply.body["errors"]["password"].is_string());
}

#[sqlx::test(migrations = "./migrations")]
async fn admin_ping_requires_admin_role(pool: MySqlPool) {
    // non-admin user
    let app = test_app(pool.clone()).await;
    register(&app, "normal").await;
    let login = send(
        &app,
        request(
            Method::POST,
            "/api/v1/auth/login",
            Some(json!({ "email": "normal@example.com", "password": "password123" })),
            None,
        ),
    )
    .await;
    let cookie = cookie_value(login.set_cookie.as_deref().unwrap());

    let forbidden = send(
        &app,
        request(Method::GET, "/api/v1/auth/admin/ping", None, Some(&cookie)),
    )
    .await;
    assert_eq!(forbidden.status, StatusCode::FORBIDDEN);

    // promote to admin and retry
    sqlx::query("UPDATE users SET role = 'admin' WHERE email = ?")
        .bind("normal@example.com")
        .execute(&pool)
        .await
        .unwrap();

    // re-login to refresh session user
    let login = send(
        &app,
        request(
            Method::POST,
            "/api/v1/auth/login",
            Some(json!({ "email": "normal@example.com", "password": "password123" })),
            None,
        ),
    )
    .await;
    let cookie = cookie_value(login.set_cookie.as_deref().unwrap());

    let ok = send(
        &app,
        request(Method::GET, "/api/v1/auth/admin/ping", None, Some(&cookie)),
    )
    .await;
    assert_eq!(ok.status, StatusCode::OK);
    assert_eq!(ok.body["data"]["message"], "pong");
}

#[sqlx::test(migrations = "./migrations")]
async fn duplicate_registration_is_rejected(pool: MySqlPool) {
    let app = test_app(pool).await;
    register(&app, "frank").await;

    let reply = register(&app, "frank").await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.body["success"], false);
    assert!(reply.body["errors"]["email"].is_string());
}

#[sqlx::test(migrations = "./migrations")]
async fn worker_processes_the_welcome_email(pool: MySqlPool) {
    let app = test_app(pool.clone()).await;
    let worker = queues::spawn(pool.clone());

    register(&app, "grace").await;

    let mut status = String::new();
    for _ in 0..40 {
        status = sqlx::query_scalar("SELECT status FROM jobs LIMIT 1")
            .fetch_optional(&pool)
            .await
            .expect("failed to read job status")
            .unwrap_or_default();

        if status == "Done" {
            break;
        }

        tokio::time::sleep(Duration::from_millis(250)).await;
    }

    worker.shutdown().await;
    assert_eq!(status, "Done", "worker must complete the queued job");
}
