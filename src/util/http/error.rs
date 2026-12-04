use std::collections::HashMap;

use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String, Option<HashMap<String, String>>),

    #[error("{0}")]
    Unauthorized(String),

    #[error("Forbidden access")]
    Forbidden,

    #[error("Resource not found")]
    NotFound,

    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("{0}")]
    Conflict(String),

    #[error("{0}")]
    TooManyRequests(String),

    #[error("Internal server error: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message, errors) = match &self {
            AppError::BadRequest(msg, errors) => (StatusCode::BAD_REQUEST, msg.clone(), errors),
            AppError::Unauthorized(message) => (StatusCode::UNAUTHORIZED, message.clone(), &None),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Forbidden access".to_string(), &None),
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                "Resource not found".to_string(),
                &None,
            ),
            AppError::Sqlx(err) => {
                tracing::error!(error = ?err, "Database operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal database error".to_string(),
                    &None,
                )
            }
            AppError::Conflict(message) => (StatusCode::CONFLICT, message.clone(), &None),
            AppError::TooManyRequests(message) => {
                (StatusCode::TOO_MANY_REQUESTS, message.clone(), &None)
            }
            AppError::Internal(msg) => {
                tracing::error!(error = %msg, "Internal application error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                    &None,
                )
            }
        };

        // Format JSON before sending error
        let body = Json(json!({
            "success": false,
            "message": message,
            "data": null,
            "errors": errors
        }));

        let mut response = (status, body).into_response();
        if status == StatusCode::TOO_MANY_REQUESTS {
            response.headers_mut().insert(
                header::RETRY_AFTER,
                axum::http::HeaderValue::from_static("60"),
            );
        }
        response
    }
}

impl AppError {
    pub fn invalid_cred() -> Self {
        Self::Unauthorized("Invalid username or password".to_string())
    }
}
