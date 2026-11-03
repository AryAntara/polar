use axum::{Json, http::StatusCode};

use crate::http::{error::AppError, res::ApiResponse};

pub mod error;
pub mod extractor;
pub mod res;

pub type HttpResult<T> = Result<(StatusCode, Json<ApiResponse<T>>), AppError>;
